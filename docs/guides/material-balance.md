# Material balance

Four tools work on one model of a field: a set of tanks, each a reservoir zone
with its fluids, rock and production history.

| Tool | What it does |
|---|---|
| `run_material_balance` | the tank pressure, fluid properties and saturations at each date of the production history |
| `analyze_material_balance` | the straight-line plots as tables with fitted lines, at the measured pressures |
| `match_material_balance` | moves zone and connection properties between limits until the calculated pressures match the measured ones |
| `forecast_material_balance` | carries the tanks on past their history: rates in and pressures out, or pressures in and production out |

All four take the same request under `reservoir_json`. Volumes are million
standard m³ (MMSm³), pressures MPa, temperatures K, compressibilities 1/MPa and
rates Sm³/day.

## The request

```json
{
  "production_zones": [ ... ],
  "connections": [ ... ],
  "production_history": [ ... ]
}
```

A zone needs `id`, `pressure` (initial), `temperature`, `reference_depth`,
`average_tank_porosity`, `average_tank_water_saturation` and `tank_fluid_data`.
What fills it decides the kind of tank.

| Kind | How to ask for it | Sized by |
|---|---|---|
| Oil, with or without a gas cap | `tank_fluid_data` is the reservoir oil then the water | `stoiip`, and `giip` or `gas_cap_ratio` for the cap |
| Gas, dry or wet | `tank_fluid_data` is a gas then the water | `giip`; `condensate_gas_ratio` for the condensate it carries |
| Gas condensate or volatile oil by equation of state | `composition`, and `tank_fluid_data` holds only the water | `giip` for a gas, `stoiip` for an oil |
| Gas over an oil leg | `composition` of the gas, with both `giip` and `stoiip` | both |

Each history is `{production_zone_id, production_start_date, data_points}`, and
each point carries the cumulative oil, gas and water produced and the water and
gas injected, with an optional measured `reservoir_pressure`.

### An oil tank

=== "Python"

    ```python
    from graphsolve import GraphSolve

    gs = GraphSolve()
    oil = {"fluid_type": "oil", "reference_oil_density": 867.5,
           "reference_gas_mw": 26.0, "dissolved_gas_ratio": 142.0}
    water = {"fluid_type": "water", "salinity": 150000.0}
    zone = {
        "id": 1, "stoiip": 80.0, "giip": 6000.0,   # MMSm3
        "pressure": 23.2, "temperature": 388.0,    # MPa, K
        "reference_depth": 2500.0,
        "average_tank_porosity": 0.15, "average_tank_water_saturation": 0.25,
        "fixed_formation_compressibility": 0.00073,  # 1/MPa
        "fixed_water_compressibility": 0.00034,
        "tank_fluid_data": [oil, water],
    }
    points = [
        {"production_date": "2016-01-01", "reservoir_pressure": 20.02,  # measured
         "cumulative_oil_produced": 5.0,
         "cumulative_gas_produced": 900.0, "cumulative_water_produced": 0.1,
         "cumulative_water_injected": 0.0, "cumulative_gas_injected": 0.0},
        {"production_date": "2020-01-01", "reservoir_pressure": 17.21,
         "cumulative_oil_produced": 10.0,
         "cumulative_gas_produced": 2100.0, "cumulative_water_produced": 0.6,
         "cumulative_water_injected": 0.0, "cumulative_gas_injected": 0.0},
    ]
    field = {
        "production_zones": [zone], "connections": [],
        "production_history": [{"production_zone_id": 1,
                                "production_start_date": "2010-01-01",
                                "data_points": points}],
    }
    response = gs.run_material_balance(reservoir_json=field)
    for point in response["result"][0]["data_points"]:
        print(point["production_date"], point["reservoir_pressure"], point["rs"])
    ```

The oil's `dissolved_gas_ratio` sets its bubble point. Below it the solution
gas-oil ratio falls with pressure and the gas that leaves the oil is free gas in
the tank. A measured `reservoir_pressure` on a point is reported against the
calculated one (`error`, in percent) and is what the plots and the match read. A gas cap belongs with an initial pressure at the bubble point; other
combinations run and are named in `warnings`.

### A gas tank

```json
{
  "id": 1, "giip": 20000.0, "condensate_gas_ratio": 0.0002,
  "pressure": 60.0, "temperature": 400.0, "reference_depth": 4000.0,
  "average_tank_porosity": 0.18, "average_tank_water_saturation": 0.25,
  "formation_compressibility_table": [[30.0, 0.001], [45.0, 0.004]],
  "fixed_water_compressibility": 0.0004,
  "associated_water_ratio": 0.5,
  "tank_fluid_data": [
    {"fluid_type": "gas", "reference_gas_mw": 19.0, "reference_oil_density": 770.0},
    {"fluid_type": "water", "salinity": 50000.0}
  ]
}
```

`condensate_gas_ratio` is the stock-tank condensate the gas carries per unit of
separator gas (Sm³/Sm³). It stays in the gas phase in the reservoir at every
pressure, so this is a dry or wet gas. A gas that drops liquid in the reservoir
needs a composition. Produced condensate goes in `cumulative_oil_produced`.

Two inputs describe an overpressured or compacting reservoir, and any kind of
zone takes them:

- `formation_compressibility_table`: rows of `[pressure, compressibility]` in
  place of the single `fixed_formation_compressibility`.
- `associated_water_ratio`: water-bearing pore volume in pressure communication
  with the zone, such as non-pay rock, over the zone's own pore volume.

Gas zones report `z_factor`, `p_over_z`, `condensate_gas_ratio`,
`gas_equivalent_produced` and `gas_equivalent_in_place`, the last two with the
condensate counted as gas.

### A compositional tank

```json
{
  "id": 1, "giip": 10000.0,
  "pressure": 40.0, "temperature": 380.0, "reference_depth": 3000.0,
  "average_tank_porosity": 0.2, "average_tank_water_saturation": 0.2,
  "tank_fluid_data": [{"fluid_type": "water", "salinity": 30000.0}],
  "composition": {
    "component_names": ["methane", "ethane", "propane", "n-butane", "n-heptane", "n-decane"],
    "mole_fractions": [0.72, 0.08, 0.05, 0.04, 0.07, 0.04]
  }
}
```

The contents are flashed at the reservoir temperature at each pressure. Below
the dew point the condensate that drops out stays in the tank: `so` is its
saturation, and the `condensate_gas_ratio` of the gas left falls.

`composition` also takes `components` (`{name, molecular_weight,
specific_gravity, boiling_point}` for one the database does not hold),
`eos_model` (`"PengRobinson"`, the default, or `"SoaveRedlichKwong"`), and
`separator_temperatures` (K) with `separator_pressures` (MPa), one per stage
with the stock tank last.

Produced gas and oil are taken from the reservoir vapour and liquid in the
amounts that give both at the surface. Where the phases cannot give both, the
gas is honoured, and `oil_unmatched` and `gas_unmatched` report what of the
history the tank did not produce. A produced condensate yield that differs from
the reported `condensate_gas_ratio` is a sign the composition or the separator
train does not describe the fluid.

### A gas over an oil leg

Give a compositional zone both `giip` and `stoiip`. The composition is the gas.
The oil is found from it: the liquid the gas drops at its dew point at the
reservoir temperature, which is the oil in equilibrium with it. Set the zone's
`pressure` to that dew point; where it is not, `warnings` gives the dew point
found. `warnings` also reports the oil's stock-tank density and solution
gas-oil ratio.

`giip` is the gas zone's separator gas and `stoiip` the oil leg's stock-tank
oil. `oil_mole_fractions` gives the oil yourself.

## Aquifers and connections

A zone's `aquifer` is one of:

```json
{"model": "fetkovich", "aquifer_initial_pressure": 27.0,
 "max_influx": 20.0, "productivity_index": 0.002}
```

```json
{"model": "carter_tracy", "aquifer_initial_pressure": 27.0,
 "aquifer_constant": 2.0, "td_per_time": 0.01}
```

`van_everdingen_hurst` takes the same fields as `carter_tracy`. Pressures are
MPa, `max_influx` million reservoir m³, `productivity_index` million m³/day/MPa,
`aquifer_constant` million m³/MPa and `td_per_time` 1/day. The influx is solved
with each date's pressure and reported as `we`.

A connection joins two zones:

```json
{"container1_id": 1, "container2_id": 2, "flow_coefficient": 20000.0}
```

`flow_coefficient` is a transmissibility in mD·m. Each phase flows down its own
potential, which is the pressure difference less the phase's gravity head
between the zones' reference depths, with the mobility and composition of the
zone it leaves. Optional `flow_potential_boundary` (MPa, default 0.00069) is
the potential difference the connection needs before it flows, and
`flow_direction` 1 or 2 makes it one-way.

How readily a phase leaves a zone is set by the zone's
`residual_oil_saturation`, `critical_gas_saturation` and
`relative_permeability`: per phase a Corey `{exponent, endpoint}` or a
`{table: [[saturation, kr], ...]}` of any shape.

Connected zones are marched through time together, and every one is reported,
with `net_oil_received`, `net_gas_received` and `net_water_received`.
Compositional zones connect to one another where they list the same components
in the same order. A connection cannot join a compositional zone to one
without a composition.

## Straight-line plots

The tools return tables. `analyze_material_balance` with `method: "history"`
takes the field, with a measured `reservoir_pressure` on at least two points of
a history, and returns for each zone the plot columns at the measured pressures
and the lines fitted through them.

=== "Python"

    ```python
    lines = gs.analyze_material_balance(
        analysis_json={"method": "history", "reservoir": field}
    )["result"]
    zone = lines["zones"][0]
    print(zone["kind"], zone["lines"]["havlena_odeh"]["stoiip"])
    print(zone["table"]["f"], zone["table"]["et"])
    ```

| Zone | Lines |
|---|---|
| Oil | `havlena_odeh` (F against Et, slope STOIIP), `campbell` (F/Et against F), `gas_cap` (STOIIP and m), `water_drive` (F/Et against We/Et) |
| Gas and compositional | `p_over_z`, `p_over_z_corrected` (for the water and rock), `roach` (gas in place and effective compressibility), and for a gas tank `cole` and `water_drive` |

The in-place volumes in the request do not enter the columns, only the fluids,
rock and gas cap ratio, so the lines are an independent read of what is in
place. A plain p/Z line that reads more gas than the corrected one is the mark
of an overpressured reservoir.

The other methods fit one line over columns you supply: `gas_pz`,
`overpressured_gas_pz`, `roach`, `cole`, `havlena_odeh`, `campbell`, `gas_cap`
and `water_drive`.

## Matching to measured pressures

`match_material_balance` takes the field with a `fit` block. Each parameter is
a property of a zone or of a connection with its limits:

```json
"fit": {
  "parameters": [
    {"zone": 1, "property": "stoiip", "min": 30.0, "max": 400.0},
    {"zone": 1, "property": "gas_cap_ratio", "min": 0.0, "max": 3.0},
    {"connection": [1, 2], "property": "flow_coefficient", "min": 100.0, "max": 1000000.0}
  ]
}
```

The result gives each parameter's fitted value, standard error and the
correlations between them, and each zone's error before and after. The tool
reference lists every property a match can move.

Fit `gas_cap_ratio` beside `stoiip` in preference to `giip`: the ratio and the
oil in place are less correlated than the two volumes are. A measured pressure
takes `reservoir_pressure_sigma` (MPa, default 0.1) for its uncertainty.
`"options": {"loss": "huber"}` in the `fit` block holds back a point that sits
well off the rest.

## Forecasting

`forecast_material_balance` takes the field with a `forecast` list. Each zone
to forecast gets dates, in time order after its history, each with one of:

- **rates**: one or more of `oil_rate`, `gas_rate` and `water_rate` (Sm³/day,
  the average over the interval that ends at the date). The tank pressure
  follows.
- **pressure**: `reservoir_pressure` (MPa) at the date. The production that
  brings the tank to it follows.

=== "Python"

    ```python
    field["forecast"] = [{
        "production_zone_id": 1,
        "points": [
            {"production_date": "2022-01-01", "oil_rate": 3000.0},
            {"production_date": "2024-01-01", "oil_rate": 2500.0},
            {"production_date": "2026-01-01", "reservoir_pressure": 15.0},
        ],
    }]
    forecast = gs.forecast_material_balance(reservoir_json=field)["result"]
    for point in forecast[0]["data_points"]:
        if point.get("forecast"):
            print(point["production_date"], point["reservoir_pressure"],
                  point["average_oil_produced"], point["producing_gas_oil_ratio"],
                  point["water_cut"])
    ```

What a zone produces together is set by `phase_split`:

- `"fractional_flow"`: each reservoir phase in proportion to its mobility at
  the tank's saturations, with the zone's relative permeability curves and
  immobile saturations. The gas-oil ratio stays at the solution ratio until
  free gas passes its critical saturation and then climbs, and water is
  produced once it is above the connate saturation.
- `"history"`: the proportions of the last interval of the zone's history.

The default is `fractional_flow` for a zone that gives `relative_permeability`
and `history` otherwise. A phase you give a rate for is produced as given, and
the others follow from the split.

A zone with no history is forecast from its initial state and needs
`production_start_date` in its forecast entry. Connected zones are forecast
together. Either kind of point takes `water_injection_rate` and
`gas_injection_rate`.

This is a forecast of the tank. It has no wells in it: a pressure implies
whatever rate reaches it, with no inflow or lift limit. A pressure the tank is
already below with nothing produced is not met, and `warnings` names it.

## Costs

`run_material_balance` and `analyze_material_balance` are priced per call.
`match_material_balance` and `forecast_material_balance` run the balance many
times and add a charge for compute time beyond the first seconds. Each tool's
page in the [reference](../reference/tools/studies.md) gives its price.
