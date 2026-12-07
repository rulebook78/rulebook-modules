//! Local process adapter for the Rulebook scenario CLI.

use rulebook_country_filter::{CountryFilterClient, Mode};
use rulebook_lockup::{LockupClient, Rule};
use rulebook_max_balance::MaxBalanceModuleClient;
use rulebook_max_holders::MaxHoldersClient;
use rulebook_testkit::Stack;
use serde::{Deserialize, Serialize};
use soroban_sdk::{testutils::Ledger as _, Address, Vec as SorobanVec};
use std::{collections::BTreeMap, error::Error, io, path::Path, process::ExitCode};
use stellar_tokens::rwa::compliance::ComplianceHook;

const DAY: u64 = 86_400;
type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Scenario {
    name: String,
    token: Token,
    investors: BTreeMap<String, Investor>,
    steps: Vec<Step>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Token {
    modules: Vec<Module>,
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
enum Module {
    MaxHolders {
        max: u32,
    },
    MaxBalance {
        max: u64,
    },
    Lockup {
        days: u32,
        #[serde(default)]
        lock_received: bool,
    },
    CountryFilter {
        mode: CountryMode,
        countries: Vec<u32>,
    },
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum CountryMode {
    Allow,
    Block,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Investor {
    country: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Step {
    mint: Option<Mint>,
    burn: Option<Burn>,
    transfer: Option<Transfer>,
    advance: Option<Advance>,
    expect: Expectation,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Mint {
    to: String,
    amount: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Burn {
    from: String,
    amount: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Transfer {
    from: String,
    to: String,
    amount: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Advance {
    days: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Expectation {
    Ok,
    BlockedBy(RuleName),
}

#[derive(Clone, Copy, Deserialize, Serialize, Eq, Ord, PartialEq, PartialOrd)]
#[serde(rename_all = "kebab-case")]
enum RuleName {
    MaxHolders,
    MaxBalance,
    Lockup,
    CountryFilter,
}

#[derive(Serialize)]
struct StepReport {
    number: usize,
    operation: String,
    expected: String,
    actual: String,
    matched: bool,
    error_code: Option<u32>,
}

#[derive(Serialize)]
struct Report {
    schema: u8,
    name: String,
    passed: bool,
    steps: Vec<StepReport>,
    balances: BTreeMap<String, String>,
}

impl RuleName {
    fn label(self) -> &'static str {
        match self {
            Self::MaxHolders => "max-holders",
            Self::MaxBalance => "max-balance",
            Self::Lockup => "lockup",
            Self::CountryFilter => "country-filter",
        }
    }

    fn from_error(code: u32) -> Option<Self> {
        match code {
            910 => Some(Self::MaxHolders),
            393 => Some(Self::MaxBalance),
            920 | 921 => Some(Self::Lockup),
            386 | 387 => Some(Self::CountryFilter),
            _ => None,
        }
    }
}

impl Module {
    fn name(&self) -> RuleName {
        match self {
            Self::MaxHolders { .. } => RuleName::MaxHolders,
            Self::MaxBalance { .. } => RuleName::MaxBalance,
            Self::Lockup { .. } => RuleName::Lockup,
            Self::CountryFilter { .. } => RuleName::CountryFilter,
        }
    }

    fn configure(&self, stack: &Stack, wasm_dir: &Path) -> Result<()> {
        let name = self.name().label().replace('-', "_");
        let path = wasm_dir.join(format!("rulebook_{name}.wasm"));
        let wasm = std::fs::read(&path).map_err(|error| format!("{}: {error}", path.display()))?;
        let env = &stack.env;
        let id = env.register(wasm.as_slice(), (stack.admin.clone(),));
        let (token, compliance, registry, admin) = (
            &stack.token,
            &stack.compliance,
            &stack.registry,
            &stack.admin,
        );
        match self {
            Self::MaxHolders { max } => {
                let client = MaxHoldersClient::new(env, &id);
                client.set_compliance_address(token, compliance, admin);
                client.set_identity_registry_storage(token, registry, admin);
                client.set_max_holders(token, max, admin);
            }
            Self::MaxBalance { max } => {
                let client = MaxBalanceModuleClient::new(env, &id);
                client.set_compliance_address(token, compliance, admin);
                client.set_identity_registry_storage(token, registry, admin);
                client.set_max_balance(token, &i128::from(*max), admin);
            }
            Self::Lockup {
                days,
                lock_received,
            } => {
                let client = LockupClient::new(env, &id);
                client.set_compliance_address(token, compliance, admin);
                client.set_rule(
                    token,
                    &Rule {
                        duration_secs: u64::from(*days) * DAY,
                        release_at: 0,
                        lock_received: *lock_received,
                    },
                    admin,
                );
            }
            Self::CountryFilter { mode, countries } => {
                let client = CountryFilterClient::new(env, &id);
                client.set_compliance_address(token, compliance, admin);
                client.set_identity_registry_storage(token, registry, admin);
                client.set_mode(
                    token,
                    &match mode {
                        CountryMode::Allow => Mode::Allow,
                        CountryMode::Block => Mode::Block,
                    },
                    admin,
                );
                client.add_countries(
                    token,
                    &SorobanVec::from_iter(env, countries.iter().copied()),
                    admin,
                );
                stack.add_module(&id, &[ComplianceHook::Transferred, ComplianceHook::Created]);
                return Ok(());
            }
        }
        stack.add_module_to_all_hooks(&id);
        Ok(())
    }
}

impl Step {
    fn execute(
        &self,
        stack: &Stack,
        investors: &BTreeMap<String, Address>,
        number: usize,
    ) -> Result<StepReport> {
        let investor = |name: &str| {
            investors
                .get(name)
                .ok_or_else(|| format!("unknown investor {name}"))
        };
        let amount = |amount: u64| {
            if amount == 0 {
                Err("amount must be positive")
            } else {
                Ok(i128::from(amount))
            }
        };
        let (operation, outcome) = match (&self.mint, &self.burn, &self.transfer, &self.advance) {
            (Some(m), None, None, None) => (
                format!("mint {} to {}", m.amount, m.to),
                stack.mint(investor(&m.to)?, amount(m.amount)?),
            ),
            (None, Some(b), None, None) => (
                format!("burn {} from {}", b.amount, b.from),
                stack.burn(investor(&b.from)?, amount(b.amount)?),
            ),
            (None, None, Some(t), None) => (
                format!("transfer {} from {} to {}", t.amount, t.from, t.to),
                stack.transfer(investor(&t.from)?, investor(&t.to)?, amount(t.amount)?),
            ),
            (None, None, None, Some(a)) => {
                let seconds = u64::from(a.days) * DAY;
                stack
                    .env
                    .ledger()
                    .timestamp()
                    .checked_add(seconds)
                    .ok_or("ledger timestamp overflow")?;
                stack.advance(seconds);
                (format!("advance {} day(s)", a.days), Ok(()))
            }
            _ => return Err("expected exactly one of mint, burn, transfer, or advance".into()),
        };
        let (actual, rule) = match outcome {
            Ok(()) => ("ok".to_owned(), None),
            Err(code) => {
                let rule = RuleName::from_error(code);
                (
                    rule.map_or_else(
                        || format!("contract error {code}"),
                        |name| name.label().to_owned(),
                    ),
                    rule,
                )
            }
        };
        let (expected, matched) = match self.expect {
            Expectation::Ok => ("ok", outcome.is_ok()),
            Expectation::BlockedBy(name) => (name.label(), rule == Some(name)),
        };
        Ok(StepReport {
            number,
            operation,
            expected: expected.into(),
            actual,
            matched,
            error_code: outcome.err(),
        })
    }
}

fn simulate(scenario: Scenario, wasm_dir: &Path) -> Result<Report> {
    if scenario.name.trim().is_empty() || scenario.investors.is_empty() || scenario.steps.is_empty()
    {
        return Err(
            "scenario requires a name, at least one investor, and at least one step".into(),
        );
    }
    let stack = Stack::for_simulation();
    let mut seen = std::collections::BTreeSet::new();
    for module in &scenario.token.modules {
        if !seen.insert(module.name()) {
            return Err(format!("duplicate {} module", module.name().label()).into());
        }
        module.configure(&stack, wasm_dir)?;
    }
    let investors = scenario
        .investors
        .iter()
        .map(|(name, investor)| {
            if !(1..=999).contains(&investor.country) || name.trim().is_empty() {
                return Err(format!(
                    "invalid investor {name}: use an ISO 3166-1 numeric country code"
                ));
            }
            Ok((name.clone(), stack.investor(investor.country)))
        })
        .collect::<std::result::Result<BTreeMap<_, _>, _>>()?;
    let steps = scenario
        .steps
        .iter()
        .enumerate()
        .map(|(i, step)| {
            step.execute(&stack, &investors, i + 1)
                .map_err(|error| format!("step {}: {error}", i + 1))
        })
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let balances = investors
        .into_iter()
        .map(|(name, address)| (name, stack.balance(&address).to_string()))
        .collect();
    Ok(Report {
        schema: 1,
        name: scenario.name,
        passed: steps.iter().all(|step| step.matched),
        steps,
        balances,
    })
}

fn run() -> Result<()> {
    let mut args = std::env::args_os().skip(1);
    let wasm_dir = args
        .next()
        .ok_or("usage: rulebook-host <module-wasm-dir>")?;
    if args.next().is_some() {
        return Err("usage: rulebook-host <module-wasm-dir>".into());
    }
    let scenario = serde_json::from_reader(io::stdin().lock())?;
    let report = simulate(scenario, Path::new(&wasm_dir))?;
    serde_json::to_writer(io::stdout().lock(), &report)?;
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("rulebook-host: {error}");
            ExitCode::from(2)
        }
    }
}
