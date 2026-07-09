# SAR proxy = calibrated B1+rms budget, warn-only

`hardware.rf_sar` estimates time-averaged RF power as **worst-window B1+rms,
computed exactly from the file's RF events, compared against a per-window
B1+rms budget curated in the scanner profile** — and its worst outcome is
`warn`, never `fail`.

**Why B1+rms, not W/kg or an opaque constant.** The quantity is
industry-standard, computable from a `.seq` file with zero free parameters,
and meaningful outside this codebase. A pseudo-W/kg output would need
reference-mass and transmit-efficiency factors the file cannot carry — the
same single degree of freedom as a budget, wearing false physical precision.
An opaque calibrated power constant would make the reported number
uninterpretable anywhere else. Only the *limit* is calibrated; the measured
value is exact physics.

**Why the budget is an empirical console fit inside a source-cited profile.**
True SAR depends on coil loading and the patient model, which only the vendor
has. Two scanner-measured GE SIGNA Premier console readings (113.4 % and
149.5 %, same session) each solve for the B1+rms at which the console reads
100 %; the two independent estimates agreed to 0.50 % and their mean is
curated in `profiles/ge-premier.yaml` with the full acquisition context
(coil configuration, registered weight, date). A future console disagreement
can then be diagnosed as calibration drift vs a different acquisition context.
Recalibration against new readings repeats the same procedure: run the check
on the measured sequences, solve each console percentage for its 100 % B1+rms
(`budget = B1+rms / √(console % / 100)`), verify the independent estimates
agree, curate the mean with its context (the internal-consistency test in
`tests/sar_fixtures.rs` pins this continuously). Profiles with nothing
citable (generic-3t) carry no SAR block and the check skips, non-silently.

**Why warn-only.** The proxy cannot certify SAR — no patient mass, no coil
loading, no B1 shimming/derating — so a `fail` would claim an authority the
model does not have, and hard-block pipelines over a number only the scanner
can certify. The warn is the signal; AGENTS.md instructs consumers to treat
any warn on a safety check as stop-and-review even though the exit code
stays 0 (the 0/1/2 contract is unchanged).

**Why at-least window semantics.** The worst window is the maximum-average
contiguous span of duration **≥** the profile's window (clamped to the scan
duration). Our two console readings are consistent with the averaging window
being snapped to whole scan segments (both measured rejections end on exact
shot boundaries: 40 × 0.500 s and 54 × 0.375 s); the actual rule is unknowable
from two data points, and an at-least maximum provably never under-reads *any*
segment snapping, while matching a fixed window on uniform trains. A fixed exact window could
under-read an edge-bunched sequence by ~25 %. This also avoids any dependency
on vendor TRID labels in a safety check.

Considered and rejected: a `--set` override for SAR fields (an easy way to
quietly silence a safety warn), a derived 6-min window with no measurement
anchoring it (would be the first uncited number in a profile), and imitating
GE's exact segment snapping (vendor-extension dependency for zero measurable
gain on the calibration set).
