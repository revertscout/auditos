## Summary

The vault can mint too many shares when it relies on stale strategy accounting.

## Vulnerability Details

`deposit` trusts a stale asset report and does not verify that the accounting still reflects real assets under management.

## Validation Steps

1. Put the strategy into a stale-accounting state.
2. Deposit new funds.
3. Compare expected shares with actual minted shares.

## Impact

The issue dilutes honest users and breaks accounting correctness.

## Recommended Fix

Refresh strategy state before pricing deposits or gate minting on validated accounting freshness.

## Additional Information

A deterministic Foundry PoC should be attached before live submission.
