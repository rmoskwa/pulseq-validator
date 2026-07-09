# pulseq-validator

Static, analytic validation of Pulseq `.seq` files: imaging metrics, k-space,
hardware/safety, vendor conformance, and file integrity. This glossary pins the
project's canonical vocabulary.

## Language

### RF safety

**B1+rms**:
The root-mean-square of the RF transmit field magnitude |B1(t)| over an
averaging window, in µT. Computable exactly from a `.seq` file's RF events;
the industry-standard scalar proxy for time-averaged RF power deposition.
_Avoid_: RF duty cycle, average B1

**SAR proxy**:
An estimate of relative RF power deposition derived only from the sequence
(B1+rms against a profile budget). A proxy is never certifying — true SAR
needs the vendor's coil-loading and patient model — so a proxy check warns
and never fails.
_Avoid_: SAR calculation, SAR monitor

**B1+rms budget**:
The profile-supplied B1+rms value, per averaging window, at which the target
scanner's SAR monitor reads 100 % of its limit. A calibrated, source-cited
curation number, not a physics constant.
_Avoid_: SAR limit, power limit

**Averaging window**:
The minimum time span over which RF power is averaged for a SAR comparison
(e.g. the scanner's short-term window), clamped to the scan duration when the
scan is shorter. The check reports the worst window: the span of at least that
length with the highest average, so no vendor segment-snapping can read hotter.

### Safety-check severity

**Warn-only safety check**:
A check whose model is an approximation (PNS, SAR proxy), so its worst
outcome is `warn`, never `fail`; it `skip`s when the profile carries no
model. Consumers must treat a safety `warn` as stop-and-review even though
the exit code stays 0.
