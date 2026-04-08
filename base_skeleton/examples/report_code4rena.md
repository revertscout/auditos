## Summary

`Vault.deposit` can over-mint shares when strategy-reported assets are stale.

## Vulnerability Details

The vault computes minted shares from a stale asset figure returned through `totalAssets`. If strategy state lags real losses, a depositor can receive more shares than deserved.

## Impact

Honest depositors and existing holders are diluted because share issuance no longer matches real assets under management.

## Proof of Concept

1. Create stale strategy accounting.
2. Call `deposit`.
3. Observe that minted shares exceed the fair amount.

## Recommended Mitigation

Refresh or validate strategy accounting before share issuance, or bound minting against trusted fresh state.
