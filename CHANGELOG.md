# Changelog

What changed in each release of the GraphSolve clients: the Python package
`graphsolve`, the TypeScript package `@graphsolve/sdk` and the Rust crate
`graphsolve`.

The three clients are built from the same API specification and release
together under the engine's version number, so each release here is the
release of the engine with the same number. Where a change affects only one
language, the entry says so.

Each release lists its changes under these headings:

- **Added**: new tools, arguments or client features.
- **Changed**: different behaviour or pricing in an existing tool.
- **Breaking**: a change that can make code that worked before fail.
  Check this heading before you upgrade.
- **Fixed**: bug fixes.
- **Docs**: new documentation and examples.

## Unreleased

## 1.0.102 — 2026-12-24

Built from engine 1.0.102. No tools added or removed.

## 1.0.100 — 2026-12-17

Built from engine 1.0.100. No tools added or removed.

## 1.0.99 — 2026-12-15

### Added

- `calculate_pipeline_traverse`: March pressure and temperature along a multi-segment pipe or well, with the pressure and temperature each given at either end and optional gas injection.

## 1.0.95 — 2026-12-09

Built from engine 1.0.95. No tools added or removed.

## 1.0.85 — 2026-12-07

Built from engine 1.0.85. No tools added or removed.

## 1.0.76 — 2026-12-05

This is the first release of the clients since 1.0.65, so it carries the
changes of engine 1.0.66 to 1.0.76. There is no 1.0.66 to 1.0.75 of the
clients.

### Breaking

- `match_pvt` now matches a black-oil fluid with a multiplier and a shift on
  each property (bubble point, Rs, Bo, viscosity) instead of searching over
  the gas gravity, oil gravity and gas-oil ratio. `config` no longer takes
  `sg_range_fraction`, `api_range_absolute`, `gor_range_fraction`,
  `max_iterations` or `tolerance`. It takes the correlations to match, by the
  names a black-oil fluid uses, `watson_characterisation_factor` and
  `oil_compressibility_treatment`.
- `match_pvt` refuses a `config` field it does not know. A misspelt
  correlation key used to be ignored and the default correlation used.
- `calculate_saturation_pressure` and the other bubble- and dew-point
  calculations on an equation of state no longer return the trivial root,
  where the new phase has the composition of the feed. A request that used to
  get that value now gets an error: a bubble point asked of a gas-condensate,
  for example.

### Changed

- The upper dew point of a gas-condensate is found where the solver used to
  return the trivial root or the low-pressure dew point. Dew points of
  condensates can differ from earlier releases.
- A dense single phase above 300 kg/m³ is labelled liquid on every
  equation-of-state path. Some supercritical states that were labelled vapour
  are now liquid.
- The asphaltene screen on a compositional network source is left out for a
  fluid with no bubble point at the source temperature.

- `run_nodal_study`: `operating_point` is the stable crossing, the
  highest-rate one where the VLP rises through the IPR. Where the VLP also
  falls through the IPR at a lower rate, the result adds
  `unstable_operating_point`.

### Added

- `convert_to_black_oil`: turn an equation-of-state composition into a
  black-oil fluid. An oil is matched to the composition's own separator test
  and differential liberation, with bubble points 10 to 40 °C below reservoir
  temperature choosing the bubble-point correlation. A gas-condensate or a gas
  returns a gas fluid with its condensate-gas ratio, and has no retrograde
  dropout.
- `match_pvt`: `lab` takes `pb_at_temperatures`, bubble points at other
  temperatures. They choose the bubble-point correlation by its temperature
  dependence.
- `welltest_rta_diagnose` takes a `tank` description. The flowing material
  balance then uses the tank method, for gas and for oil below its bubble
  point, and returns a P10/P50/P90 range of the volume in place.
- Black-oil fluids take `dead_oil_viscosity_correlation`,
  `saturated_oil_viscosity_correlation` and
  `undersaturated_oil_viscosity_correlation`. Each replaces that member of the
  `oil_viscosity_correlation` family.
- Black-oil fluids take `watson_characterisation_factor` and
  `match_parameters`, a multiplier and shift on the bubble point, Rs, Bo, oil
  compressibility and oil viscosity.
- New correlations: `lasater`, `farshad`, `dindoruk_christman` and `velarde`
  for the bubble point and Rs; `farshad`, `dindoruk_christman` and
  `al_marhoun_1992` for Bo; `dindoruk_christman` for oil compressibility.
- `list_correlations` takes the categories `formation_volume_factor`,
  `dead_oil_viscosity`, `saturated_oil_viscosity` and
  `undersaturated_oil_viscosity`.
- `aggregate_type_well` takes `max_life`.
- `calculate_esp_drive`: One drive (ESP motor or surface electric motor with its VSD, transformer, cable and cooling) at a shaft demand: load, current, voltages, losses, surface power, housing and winding temperatures.
- `calculate_hydrocyclone`: Deoiling hydrocyclone: calibrated inlet and outlet losses with a corrected grade curve or a reduced migration model, closed by the exact carrier-water split; recoveries, outlet oil-in-water, cut sizes and port pressures.
- `forecast_material_balance`: forecast a field of tanks beyond its production
  history. Each zone is given dates with either its rates, from which the tank
  pressure follows, or its reservoir pressure, from which the production
  follows. The gas-oil ratio and water cut come from the tank's fractional flow
  where the zone gives relative permeability curves, and from the last interval
  of its history otherwise.
- `match_material_balance`: match a field of tanks to measured reservoir
  pressures. Zone and connection properties move between limits in an
  interior-point least-squares search, and the result carries standard errors
  and correlations.
- `run_material_balance` takes gas tanks: a zone whose first tank fluid is a gas
  is sized by `giip`, and `condensate_gas_ratio` gives the condensate it
  carries. Results add `z_factor`, `p_over_z`, `condensate_gas_ratio`,
  `gas_equivalent_produced` and `gas_equivalent_in_place`.
- `run_material_balance` takes compositional tanks: a zone with a `composition`
  is flashed on a cubic equation of state at each pressure, so condensate that
  drops out below the dew point stays in the tank. With both `giip` and
  `stoiip` the zone is a gas over an oil leg in equilibrium with it.
- `run_material_balance`: any zone takes `formation_compressibility_table` and
  `associated_water_ratio`, for an overpressured or compacting reservoir.
- `run_material_balance`: zones take an `aquifer` (Fetkovich, Carter-Tracy or
  van Everdingen-Hurst), and `connections` between zones are transmissibilities
  through which each phase flows down its own potential. Zones take
  `residual_oil_saturation`, `critical_gas_saturation` and
  `relative_permeability`.
- `analyze_material_balance` takes `method: "history"`: given a field with
  measured pressures, it returns per zone the plot columns at those pressures
  and the fitted lines (Havlena-Odeh, Campbell, gas cap, water drive, p/Z,
  corrected p/Z, Roach, Cole). The methods `gas_cap`, `campbell`, `cole`,
  `water_drive`, `overpressured_gas_pz` and `roach` fit one line over columns
  you supply.
- `welltest_deconvolve`: Pressure-rate deconvolution (von Schroeter) of a multi-rate history into the well's constant-unit-rate response and its derivative, with the initial pressure, regularisation by the discrepancy principle, per-period misfits and regime identification of the result.
- `welltest_detect`: Shut-in, falloff, drawdown and injection detection: every candidate with onset, features, score, class and reason codes.
- `welltest_diagnose`: Pressure change and Bourdet derivative of a measured buildup or drawdown against the superposition time, with a semilog line (k, skin, p*) and the radius of investigation.
- `welltest_fit`: Bounded Levenberg–Marquardt regression of a pressure-transient model on measured data with calibrated 95% intervals, correlations and residual diagnostics.
- `welltest_qc`: Gauge quality control: resolution, noise floor, spikes, gaps, frozen stretches, out-of-range samples; nothing dropped.
- `welltest_rta_diagnose`: Rate-transient diagnostics of a production history: material-balance time, Blasingame and NPI integrals and derivatives, Agarwal-Gardner coordinates, flowing material balance (pore volume, in place; with a tank description, for gas and for oil below its bubble point, with a P10/P50/P90 range) and an Arps decline with P10/P50/P90 forecast.
- `welltest_rta_fit`: Match the reservoir model to the whole production history (variable rate, variable pressure) by superposition; returns the fitted parameters with intervals and the model pressure at the fitted samples.
- `welltest_rta_forecast`: Constant-pressure production forecast from the fitted reservoir model, honouring the pressure history by superposition, with P10/P50/P90 bands from the fit covariance.
- `welltest_simulate`: Forward pressure-transient model of one well for a rate history: Laplace-domain composition of reservoir, well, boundary, skin and storage, superposed in time.
- `welltest_static_pressure`: p* by Horner on the radial plateau, average drainage pressure (MBH through the model, or Dietz), shut-in pressure at a reference elapsed time.
- `welltest_surveillance_review`: Record the engineer's accept-or-reject decision on a needs_review event; returns the chained snapshot.
- `welltest_surveillance_step`: One pass of the time-lapse well-test loop: detect, synchronise, fit against the reference, decide, notify; returns the chained snapshot.
- `welltest_sync_rates`: Step rate history aligned to an event: zero from t0, full detail before it, earlier history merged with volume conserved.

### Fixed

- `run_material_balance` gave wrong pressures below the bubble point: the
  solution gas-oil ratio was held at its initial value. It now follows the
  pressure, and gas that comes out of solution is free gas in the tank.
  Pressures above the bubble point also change, by up to about 1 MPa on the
  cases checked.

### Docs

- New guide: [Material balance](https://datainsightsai.github.io/graphsolve-sdk/guides/material-balance/).

## 1.0.65 — 2026-11-14

The clients now take the engine's version number: this release was generated
from the engine 1.0.65 API. There is no 1.0.51 to 1.0.64 of the clients.

### Added

- `run_transient_field` takes `slug_tracking` (a single line, off by default).
  It tracks slug bodies as objects on a coarse grid, with cells of tens of
  diameters, so slugging can be followed on a line of tens of kilometres. The
  response adds `tracked_slugs`: the `events` (born, merged, died, left,
  released) and, at each record, every body's front, tail, velocities and mean
  holdup. It costs several times a plain run.
- `run_transient_field`: an outlet choke takes `downstream_resistance`
  (`gas` and `liquid`, in Pa per Sm³/s). The choke then discharges against
  `outlet_pressure` plus the resistances times the rates through it, as a line
  to a separator does.
- `run_transient_field`, `run_transient_flux` and `run_transient_wave` take a
  `closure` block, for studies that move one mechanism of the flow structure
  at a time. Each field is optional and defaults to the calibrated value. A
  value out of range, or on a scheme that does not take it, is refused by
  name. The fields:
  - oil and water: `emulsion`, `oil_water_slip`, `inversion_water_cut`,
    `oil_water_interface` and `dispersed_cap`;
  - the slug unit: `noslip_froude`, `malnes_coefficient`, `bubble_c0`,
    `bubble_drift_coefficient` and `body_gas_drift_m_s`;
  - the film: `annular_onset`, `taylor_film_friction`,
    `dense_gas_film_friction`, `entrainment_cap`, `film_lift_angle_floor` and
    `distributed_limit`;
  - the stratified layer: `kh_band` and `wave_friction`;
  - `regime_screens`, and on Field and Flux `zone_band`.
- `trickle_detail` takes the same fields under `options`, so a screen can read
  the structure a run carries.

### Changed

- All three clients are released together with the engine and carry its
  version number. Before this release only the major and minor numbers
  matched.

### Docs

- The transient guide has two new sections: closure studies (the protocol,
  the fields by mechanism and a sweep example) and slug tracking on a long
  line.

## 1.0.50 — 2026-11-03

### Added

- `trickle_detail`: the TRICKLE three-phase flow
  structure at one point, as the transient solvers read it. It returns the
  regime weights, holdups, phase velocities and pressure gradient, the slug
  unit, the oil-water structure, and the forces on each phase and interface.
  It costs 1 credit. It also returns:
  - `stability`: how close the flow is to each regime boundary
    (`margins`), the separated and distributed solutions the regime choice
    weighed (`candidates`), and whether more than one steady state exists.
    Near horizontal, `well_posedness` compares the layer's slip with the
    inviscid Kelvin-Helmholtz limit of the two-fluid model.
  - `stability.flags`: the conditions found, named in words. Examples:
    `long_wave_unstable`, `near_inviscid_kh_limit`, `bistable`,
    `slug_film_falls_back` and `film_cannot_be_carried_liquid_loading`.
  - A scan along the gas superficial velocity at the point's liquid rates,
    unless `scan` is false. It gives the gradient's slopes, which side of the
    gradient minimum the point is on, and where the onsets lie.
  - With `evaluate_at`, the forces at imposed holdups and velocities.
- `calculate_trickle_inputs` (103 tools in all): the in-situ inputs
  `trickle_detail` reads at one point (densities, viscosities, interfacial
  tensions and superficial velocities), from standard rates, pressure,
  temperature, diameter and a black-oil, table or equation-of-state fluid.
  It costs 1 credit.
- `TRICKLE` is a new `correlation` on `calculate_pressure_drop`.
- Transient runs: `run_transient_field`, `run_transient_flux` and
  `run_transient_wave` now all run on the TRICKLE three-phase flow structure
  by default. The request takes these new options:
  - `flow_model`: `trickle` (the water moves at its own velocity),
    `goat` (GOAT's two-fluid closure on one lumped liquid) or `tfs`
    (Wave's two-fluid friction; Wave only).
  - A line form: a `source` node, a `line` of pipe edges with an optional
    outlet choke, and a `sink` node, written in the network solver's schema.
    The source can be a fixed rate or a well inflow model.
  - `gas_transfer`: how quickly gas leaves and re-enters solution, for Field
    and Flux.
  - `slug_capturing` (Field only): slugs form on the grid.
  - `steps`: time-step controls for Field and Flux.
  - `equipment` (Field only): a well inflow table or model, gas-lift points
    with or without an annulus valve, a separator, and gas volume behind the
    inlet.
  - Field networks: several branches that gather or split, with one outlet
    or several.
  - New output variables: `oil_holdup`, `water_holdup`, `oil_velocity` and
    `water_velocity`.
- `calculate_water_properties` takes `density_correlation` and
  `viscosity_correlation`.
- `solve_network` accepts a `solver_profile` block. A model exported from the
  app solves with the profile its tab names.
- `run_forecast` with the optimise engine applies the optimiser targets
  (control bounds, constraint limits and objective weights and prices).
  These were accepted before but not applied.

### Changed

- Transient runs build each fluid's property table from the engine's own
  fluid model. For a black-oil or table fluid, `fluid_type`, the correlation
  choices and `pvt_table` are now used; before, only
  `reference_oil_density`, `dissolved_gas_ratio`, `reference_gas_mw` and
  `salinity` were read, through a fixed correlation set. For an
  equation-of-state fluid, `pvt.salinity_ppm` now sets the water's salinity.
  Results for the same request differ from 1.0.42.
- Transient runs: the fixed pressure windows are gone. Each scheme now works
  inside the pressure and temperature range of its fluid table (`pvt`). Wave
  clamps a cell to that range, Flux retries a step that would leave it, and
  Field continues the properties from the range's edge. Widen `pvt` for a run
  that may leave the range. The default `pvt.temperature_nodes` is now 36 (was 24).
- Transient runs: a `water_salinity` first given at a later event now ramps
  from the fluid's own salinity.
- `run_forecast`: a `max_iter` or `tolerance` in `solver_settings` now
  replaces the network's own for each step's solve.
- `calculate_choke_pressure_drop` with a `composition` now uses Sachdeva's
  model for every slip model, with the network's default pressure recovery.
- No prices changed.

### Breaking

- Transient runs, network form: each edge's `pipe_geometry` is now laid out
  as a network solve lays it, from the `target` end to the `source` end.
  Before, it ran from `source` to `target`. If an edge has more than one
  segment, check its order.
- Transient runs, network form: an annulus or restriction segment in the
  path is now refused. Before, it was dropped silently. Remove it from the
  path.
- Transient runs: a black-oil or table fluid must now give
  `reference_oil_density` and `reference_gas_mw`.
- **Rust only:** `FlowCorrelationName` has a new `Trickle` variant. A `match`
  without a wildcard arm needs one more arm. `CalculateWaterPropertiesParams`
  has two new `Option` fields. A struct literal without
  `..Default::default()` must set them.

### Fixed

- `solve_network`: two separators feeding one header no longer fail with a
  singular system. Every separator outlet now flows out of its vessel.
- **Python only:** `graphsolve.__version__` now reports the installed
  version. It was stuck at `"1.0.0"`.

### Docs

- A guide, *Transient runs and flow stability*: which transient scheme to
  use, and how to read `trickle_detail`'s stability flags as a five-step
  screen (Steady, Watch, Mechanism, Act) with the evidence behind it.
- `examples/basics/06_flow_stability.py` runs that screen at one point.

## 1.0.42 — 2026-10-08

### Added

- Three equipment tools (101 tools in all):
  - `calculate_turbo_machine`
  - `analyse_turbo_performance`
  - `calculate_compression_train`
- Compositional equipment calculations. The compressor, turbine, multistage,
  screw and reciprocating compressor tools take a `composition` and a path
  method. The JT valve, isenthalpic temperature, heater/cooler, choke pressure
  drop and pump tools take a `composition`.

### Changed

- `fluid` is now optional on `calculate_compressor`, `calculate_turbine`,
  `calculate_multistage_compressor`, `calculate_jt_valve`,
  `calculate_isenthalpic_temperature`, `calculate_heater_cooler` and
  `calculate_pump`. `gas_rate`, `oil_rate` and `water_rate` are now optional
  on `calculate_choke_pressure_drop`. A call can describe the fluid with a
  `composition` instead.
- Pricing: thirteen equipment tools now cost 1 credit plus 1 credit for each
  250 ms of compute beyond the first 250 ms. These were previously a flat
  1 credit:
  - `calculate_compressor`, `calculate_multistage_compressor`,
    `calculate_screw_compressor`, `calculate_reciprocating_compressor`
  - `calculate_turbine`, `calculate_pump`
  - `calculate_jt_valve`, `calculate_isenthalpic_temperature`,
    `calculate_heater_cooler`
  - `calculate_choke_pressure_drop`

  The three new tools use the same pricing. For how charges are calculated,
  see [Billing and credits](https://datainsightsai.github.io/graphsolve-sdk/guides/billing/).

### Breaking

- **Rust only:** the arguments that became optional are now `Option` fields
  on their `…Params` structs. Code that sets them must wrap the value in
  `Some(...)`. Python and TypeScript callers do not need to change anything.

### Docs

- A [documentation site](https://datainsightsai.github.io/graphsolve-sdk/) with:
  - getting-started pages and guides, with code in Python, TypeScript and Rust
  - a worked single-well example
  - a reference page for every tool, giving its arguments and price
  - API references for each client and the HTTP API
- A new example,
  [Compressors and compositional equipment](https://datainsightsai.github.io/graphsolve-sdk/examples/equipment/),
  covers a mapped compressor, a compression train with knockout, a JT valve
  and a condensing cooler on compositions, and a compressor calibrated from
  test points.
- The [Units](https://datainsightsai.github.io/graphsolve-sdk/guides/units/)
  guide now covers compositions and explains that the equipment tools take
  rates in Sm3/day.
- Short starter scripts in
  [`examples/basics`](https://github.com/DataInsightsAI/graphsolve-sdk/tree/main/examples/basics):
  EOS flash, pressure gradient, pipeline and choke pressure drop, and a
  compressor.

## 1.0.40 — 2026-09-30

### Added

- Nine tools (98 tools in all):
  - `calculate_critical_point`: the true critical point of a mixture with a
    cubic EOS.
  - `calculate_pump`: centrifugal pump or ESP performance at one suction
    state.
  - `import_prp_fluid`: imports a PVTsim `.prp` fluid file as a composition.
  - `partition_acid_gas_in_water`: dissolved CO2 and H2S in produced water,
    and the resulting in-situ pH.
  - `run_gas_depletion`: a gas-reservoir depletion study.
  - `run_mmp_probe`: a mixing-cell miscibility test at one pressure.
  - `run_nodal_study`: nodal analysis of one well inside a network.
  - `run_pvt_regression_suite`: compares several PVT experiments with lab
    data.
  - `screen_scale_risk`: mineral-scale saturation indices from a
    produced-water analysis.

### Breaking

- `calculate_gas_dew_point` now requires `condensate_gas_ratio_stb_per_mmscf`.

### Fixed

- **Rust only:** enum variants with descriptions longer than one line now
  generate valid doc comments.
