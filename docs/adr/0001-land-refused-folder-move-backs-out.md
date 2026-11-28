# 0001: mr land's refused folder move is recovered with mr back-out

- Date: 2026-11-28
- Decided by: Designer-Mortar, on Orc-Mortar's recommendation (#5273, #5644)
- Spec changed: SPEC-cli 06, the `mr land` row: after a refused move of the integration folder, next names
  `mr back-out`, then land the batch again.

## Why
When `mr land` lands but the integration folder's move is refused, another zone may append to the batch before the
repeat. The repeat then cannot finish the folder move, because integration is no longer at that landing. Backing out
the batch and landing it again recovers every case with verbs that already exist, so no new recovery path is built.
