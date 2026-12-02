# Changelog

## 0.2.0 (2026-12-02)

- `alchemy --find EXPERIMENT` opens on an experiment, as picking it with
  `x` does. It matches the experiment's name, then the names of what
  goes into it, then its goal and hint: `--find "iodine clock"`,
  `--find "flame test"`, `--find "silver chloride"`, `--find carbonate`.
  When nothing matches, it opens as usual and says so.
- `alchemy --png FILE [--find EXPERIMENT] [--size 120x50]` writes the
  bench at the end of that experiment to a PNG and exits, with no
  terminal: the experiment done the way its hint says, in the first
  glass, with the flame over it for the flame test. `--size` is in
  character cells of 10 × 20 pixels: `--size 160x45` gives 1600 × 900.
- Each experiment now carries the steps that pass it. The test runs
  them, so the hint, the test and the picture cannot drift apart.
- Two hints name what a search may ask for: baking soda is sodium
  bicarbonate, and dipping the wire is a flame test.
