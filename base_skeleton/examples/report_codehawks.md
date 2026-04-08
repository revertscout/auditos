## Summary

`Vault.deposit` can over-mint shares because share issuance trusts stale strategy-reported assets.

## Vulnerability Details

The protocol assumes `totalAssets` is fresh at the moment of deposit. When that assumption breaks, the vault mints shares against outdated accounting.

## Impact

A malicious or opportunistic depositor can receive more shares than deserved, diluting honest users.

## Tools Used

- Foundry PoC
- trace inspection

## Recommended Mitigation

Require fresh accounting before minting shares or introduce a safer share-pricing mechanism.
