# Lifecycle of a module

A module goes through the same states for every token it serves. The states are per token: one module
deployment can be live for one token and still unconfigured for another.

```
            deploy(admin)
                 │
                 ▼
        ┌─────────────────┐   set_compliance_address
        │  Deployed       │   set_identity_registry_storage
        │  (unconfigured) │   set_max_holders / set_rule / set_mode ...
        └────────┬────────┘
                 ▼
        ┌─────────────────┐   preset_holder / preset_id_balance / preset_lock
        │  Configured     │   (only when the token already has holders)
        │                 │   mark_preset_completed
        └────────┬────────┘
                 │ compliance.add_module_to(hook, module) for every listed hook
                 ▼
        ┌─────────────────┐   every mint, transfer and burn runs the hooks
        │  Enforcing      │   the admin can still change the rule
        └────────┬────────┘
                 │ compliance.remove_module_from(hook, module)
                 ▼
        ┌─────────────────┐   state stays in the module; books stop updating
        │  Unbound        │
        └─────────────────┘
```

## Step by step

1. **Deploy.** `stellar contract deploy --wasm rulebook_<module>.wasm -- --admin <G... or C...>`. The admin
   configures the module for every token. Use a multisig account or a smart account in production.
2. **Bind to the token.** `set_compliance_address(token, compliance, operator)`. From now on, only that
   compliance contract can call the hooks that write state for `token`.
3. **Point to the identity registry.** `set_identity_registry_storage(token, irs, operator)` for every
   module except `lockup`.
4. **Configure the rule.** See each module page.
5. **Preset existing holders.** Only if the token already has holders. `max-holders` and `max-balance`
   need every identity's current balance, `lockup` needs any lock that should survive. Then
   `mark_preset_completed(token, operator)`; presets are refused afterwards (903 or 395).
6. **Register on the hooks.** On the compliance contract, `add_module_to(hook, module, operator)` for every
   hook the module lists. Missing a hook makes the books drift: for example a `max-holders` module not
   registered on `Destroyed` never frees a slot when a holder burns out.
7. **Operate.** The admin can change the cap, the rule, the class durations or the country list at any
   time. Existing lots keep their unlock time when the lockup rule changes.
8. **Hand over.** `transfer_admin(new_admin, operator)` needs both the current and the new admin to sign,
   so control cannot go to an address nobody controls.

## Worked example: holder count

A fund caps holders at 2 and has three German or French investors (from the simulator's `fund.yaml`):

| Step | Operation | Holder count before | After | Result |
|---|---|---|---|---|
| 1 | mint 800 to anna | 0 | 1 | ok |
| 2 | mint 100 to ben | 1 | 2 | ok |
| 3 | mint 1 to chloe | 2 | 3 > 2 | rejected, 910 |
| 4 | transfer 800 anna → ben (after the lockup) | 2 | 1 | ok, anna holds 0 |
| 5 | transfer 100 ben → chloe | 1 | 2 | ok |

Step 3 fails because it would **raise** the count above the cap. Step 5 passes because anna sold out in
step 4 and freed her slot.
