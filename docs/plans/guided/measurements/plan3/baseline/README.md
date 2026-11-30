# Baseline (step 1)

`git archive HEAD` to `/tmp/470M1-base-plan3`, release build. The binary
sha256 is `dd99f0f2…5065b`, plan2's recorded candidate, and the guard cell
counters and `.pvr` sha256 are plan2's (`714723…54b3`, `32ffb3…8684`,
`50f062…d5d0`). No mismatch; the plan continues.

`model/` records the ungraded model on `core` (mate 15, 304,690 nodes,
3,929,183 child evals, proof `512eb7…34c5`) and `deep-win` (mate 20, 610,730
nodes, 8,025,821 evals, proof `0f5cf9…0b59`). `strong-model/` adds three
strong cells for the default-off check.
