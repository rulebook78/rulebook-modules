# Guide for contract developers

You want to change a module, add a new one, or reuse the modules in your own token stack.

## Repository layout

```
rulebook-modules/
├── contracts/
│   ├── shared/          # RulebookError, admin, TTL helpers, identity resolution (no entry points)
│   ├── max-holders/     # src/lib.rs + src/test.rs
│   ├── max-balance/
│   ├── lockup/
│   └── country-filter/
├── testkit/             # test-only SEP-57 stack from OpenZeppelin parts (token, compliance, registry, verifier)
├── tests/tests/oz_token.rs   # all four compiled modules on one token, plus a cost guard
├── simulator-host/      # rulebook-host: runs JSON scenarios against the compiled Wasm
├── scripts/             # deploy-testnet.sh, create-issues.sh
└── docs/                # this documentation (GitBook)
```

## Anatomy of a module

Every module is a `#[contract]` that implements OpenZeppelin's `ComplianceModule` trait:

```rust
#[contractimpl(contracttrait)]
impl ComplianceModule for MaxHolders {
    fn on_transfer(e: &Env, from: AccountSnapshot, to: AccountSnapshot,
                   amount: i128, kind: TransferKind, token: Address) {
        get_compliance_address(e, &token).require_auth(); // only the bound compliance contract
        // ... update books, then panic_with_error!(e, RulebookError::X) to reject
    }
    fn on_created(e: &Env, to: AccountSnapshot, amount: i128, token: Address) { /* ... */ }
    fn on_destroyed(e: &Env, from: AccountSnapshot, amount: i128, token: Address) { /* ... */ }
    fn name(e: &Env) -> String { String::from_str(e, "max-holders") }
    fn set_compliance_address(e: &Env, token: Address, compliance: Address, operator: Address) {
        shared::require_admin(e, &operator);
        set_compliance_address(e, &token, &compliance);
    }
}
```

Rules every module follows (checked in review):

1. **Key all state by token.** One deployment serves many tokens.
2. **Authenticate the compliance contract** in every hook that writes state.
3. **Fail closed.** Unconfigured tokens are rejected with `NotConfigured` (901).
4. **Decide `Forced` and `Recovery`** behaviour explicitly and test it.
5. **One error code per rejection reason**, added to `RulebookError` in `contracts/shared`. New modules
   take the next free block (930, 940, ...).
6. **No `unwrap()` outside tests, no floats, checked arithmetic.**
7. **Bounded loops and lists.** `lockup` caps lots at `MAX_LOTS` (100).
8. **Persistent storage through `rulebook_shared::read` / `write`**, which extend TTLs.
9. **A docs page** under `docs/modules/` with the not-legal-advice notice, linked from `docs/SUMMARY.md`.

## Testing a module

Unit tests use the test stack and the native contract:

```rust
let s = Stack::new();                                   // token, compliance, registry, verifier
let id = s.env.register(MaxHolders, (s.admin.clone(),));
let m = MaxHoldersClient::new(&s.env, &id);
m.set_compliance_address(&s.token, &s.compliance, &s.admin);
m.set_identity_registry_storage(&s.token, &s.registry, &s.admin);
m.set_max_holders(&s.token, &1, &s.admin);
s.add_module_to_all_hooks(&id);

let (a, b) = (s.investor(276), s.investor(276));
s.mint(&a, 10).unwrap();
assert_eq!(s.mint(&b, 1), Err(910));                    // Result<(), u32>: the contract error code
```

Integration tests in `tests/` register the **compiled Wasm** instead, so they run the bytes you deploy and
count VM costs. Run `stellar contract build` before them.

## Using a module from your own stack

The modules only rely on OpenZeppelin's compliance and identity registry interfaces. Any compliance
contract that calls `on_transfer`, `on_created` and `on_destroyed` with the 0.8.0 signatures, and any
identity registry storage with `stored_identity`, `get_recovered_to` and the country data interface,
will work. Pin `stellar-tokens = "=0.8.0"`; the hook signatures and error codes changed between 0.7 and
0.8 and may change again.

## Next steps

- [Setup](../developer/setup.md) and [Testing and CI](../developer/testing.md)
- [Contract interface](../reference/contracts.md)
- [Wave issues](../wave-issues.md) for scoped work
