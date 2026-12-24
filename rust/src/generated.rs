//! Typed methods for every tool in the GraphSolve API.
//!
//! GENERATED FROM spec/graphsolve-v1.json — DO NOT EDIT BY HAND.
//! Run `python emit/emit_rust.py` after a spec change; CI fails if this
//! file and the spec disagree.
//!
//! Engine API version: 1.0.102
//! Tools: 122

use serde::{Deserialize, Serialize};

use crate::{GraphSolve, Result, ToolResponse};

/// Every tool this client knows about, in the order the API lists them.
pub const TOOL_NAMES: [&str; 122] = [
    "adjust_composition_to_gor",
    "adjust_composition_to_phase_ratio",
    "aggregate_type_well",
    "allocate_production",
    "analyse_turbo_performance",
    "analyze_material_balance",
    "calculate_aquifer_influx",
    "calculate_choke_pressure_drop",
    "calculate_choke_size",
    "calculate_compression_train",
    "calculate_compressor",
    "calculate_corrosion_rate",
    "calculate_critical_point",
    "calculate_erosional_velocity",
    "calculate_esp_drive",
    "calculate_fluid_properties",
    "calculate_gas_dew_point",
    "calculate_heater_cooler",
    "calculate_hydrate_temperature",
    "calculate_hydrocyclone",
    "calculate_isenthalpic_temperature",
    "calculate_jt_valve",
    "calculate_mmp",
    "calculate_mpfm_allocation",
    "calculate_multistage_compressor",
    "calculate_nodal_analysis",
    "calculate_phase_cuts",
    "calculate_pipe_traverse",
    "calculate_pipeline_traverse",
    "calculate_pressure_drop",
    "calculate_pump",
    "calculate_pump_head",
    "calculate_rate_from_choke",
    "calculate_reciprocating_compressor",
    "calculate_reid_vapour_pressure",
    "calculate_saturation_pressure",
    "calculate_screw_compressor",
    "calculate_trickle_inputs",
    "calculate_turbine",
    "calculate_turbo_machine",
    "calculate_volumetrics",
    "calculate_water_properties",
    "calculate_wax_deposition_rate",
    "characterize_pseudo_component",
    "compare_pipeline_correlations",
    "compare_pressure_drop_correlations",
    "compute_statistics",
    "convert_to_black_oil",
    "convert_units",
    "evaluate_flow_assurance_profile",
    "fit_decline",
    "flash_to_surface",
    "forecast_material_balance",
    "generate_decline",
    "generate_ipr_curve",
    "generate_phase_envelope",
    "generate_samples",
    "generate_type_curve",
    "get_eos_component",
    "import_prp_fluid",
    "list_correlations",
    "list_edge_types",
    "list_eos_binary_interactions",
    "list_eos_components",
    "list_flow_assurance_models",
    "list_fluid_types",
    "list_node_types",
    "list_transient_solvers",
    "match_fetkovich_ab",
    "match_forchheimer_ab",
    "match_material_balance",
    "match_parameters",
    "match_productivity_index",
    "match_pvt",
    "match_skin",
    "optimise_network",
    "partition_acid_gas_in_water",
    "rta_diagnostics",
    "run_cce",
    "run_cvd",
    "run_dle",
    "run_eos_flash",
    "run_forecast",
    "run_gas_depletion",
    "run_material_balance",
    "run_mmp_probe",
    "run_molecule_tracking",
    "run_nodal_study",
    "run_parametric_study",
    "run_process_graph",
    "run_pvt_regression_suite",
    "run_separator_test",
    "run_swelling_test",
    "run_transient_field",
    "run_transient_flux",
    "run_transient_wave",
    "screen_asphaltene_risk",
    "screen_hydrate_risk",
    "screen_liquid_loading",
    "screen_scale_risk",
    "screen_wax_risk",
    "solve_network",
    "solve_network_map",
    "split_plus_fraction",
    "transient_bhp_history",
    "transient_rate_history",
    "trickle_detail",
    "tune_mpfm_allocation",
    "validate_solver_payload",
    "welltest_deconvolve",
    "welltest_detect",
    "welltest_diagnose",
    "welltest_fit",
    "welltest_qc",
    "welltest_rta_diagnose",
    "welltest_rta_fit",
    "welltest_rta_forecast",
    "welltest_simulate",
    "welltest_static_pressure",
    "welltest_surveillance_review",
    "welltest_surveillance_step",
    "welltest_sync_rates",
];

/// Internal corrosion rate model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum CorrosionModelName {
    /// Sweet CO2 corrosion. Default.
    #[default]
    #[serde(rename = "de_waard_lotz")]
    DeWaardLotz,
    /// de Waard-Lotz with the Mariaca H2S regime factor.
    #[serde(rename = "sour")]
    Sour,
    /// NORSOK M-506, shear- and pH-dependent.
    #[serde(rename = "norsok_m506")]
    NorsokM506,
}

/// Cubic equation of state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum EosModelName {
    /// Peng-Robinson, with the 1978 alpha function for acentric factors above
    /// 0.49. Default.
    #[default]
    #[serde(rename = "PengRobinson")]
    PengRobinson,
    /// Soave-Redlich-Kwong.
    #[serde(rename = "SoaveRedlichKwong")]
    SoaveRedlichKwong,
}

/// Phase viscosity model for the EOS property report.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum EosViscosityModelName {
    /// Chosen from the phase's reduced density and molecular weight. Default.
    #[default]
    #[serde(rename = "auto")]
    Auto,
    /// Lucas corresponding-states gas viscosity (low pressure).
    #[serde(rename = "lucas")]
    Lucas,
    /// Lohrenz-Bray-Clark dense-fluid mixture viscosity.
    #[serde(rename = "lbc")]
    Lbc,
    /// Wilke mixing rule over pure-component low-pressure gas viscosities.
    #[serde(rename = "wilke")]
    Wilke,
    /// Herning-Zipperer gas mixing rule.
    #[serde(rename = "herning_zipperer")]
    HerningZipperer,
    /// Chapman-Enskog dilute-gas kinetic theory.
    #[serde(rename = "chapman_enskog")]
    ChapmanEnskog,
    /// Pedersen corresponding states with a methane reference.
    #[serde(rename = "pedersen")]
    Pedersen,
    /// TRAPP extended corresponding states.
    #[serde(rename = "trapp")]
    Trapp,
    /// Yarranton expanded-fluid model (heavy oils, all densities).
    #[serde(rename = "expanded_fluid")]
    ExpandedFluid,
    /// Burgoyne-Nielsen-Stanko black-oil correlation.
    #[serde(rename = "burgoyne_nielsen_stanko")]
    BurgoyneNielsenStanko,
}

/// Equation of state for `run_eos_flash`: the two cubics, or GERG-2008 for
/// single-phase gas properties.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum FlashEosModelName {
    /// Peng-Robinson, with the 1978 alpha function for acentric factors above
    /// 0.49. Default.
    #[default]
    #[serde(rename = "PengRobinson")]
    PengRobinson,
    /// Soave-Redlich-Kwong.
    #[serde(rename = "SoaveRedlichKwong")]
    SoaveRedlichKwong,
    /// GERG-2008 reference equation for natural gases (Kunz and Wagner, 2012).
    /// Single phase only: the fluid is treated as one gas phase whatever its
    /// state, with no phase split. Covers 21 components: methane to n-decane,
    /// nitrogen, carbon dioxide, hydrogen sulfide, water, oxygen, argon,
    /// helium, hydrogen and carbon monoxide.
    #[serde(rename = "Gerg2008")]
    Gerg2008,
}

/// Which pair of state variables the flash is specified by.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum FlashTypeName {
    /// Pressure and temperature. Default.
    #[default]
    #[serde(rename = "pt")]
    Pt,
    /// Pressure and molar enthalpy: solves for the temperature at which the
    /// feed's molar enthalpy equals `enthalpy_j_per_mol`.
    #[serde(rename = "ph")]
    Ph,
    /// Pressure and molar entropy: solves for the temperature at which the
    /// feed's molar entropy equals `entropy_j_per_mol_k`.
    #[serde(rename = "ps")]
    Ps,
}

/// Canonical name of a multiphase pressure-drop correlation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum FlowCorrelationName {
    #[serde(rename = "Aziz")]
    Aziz,
    #[serde(rename = "Baxendell-Thomas")]
    BaxendellThomas,
    #[serde(rename = "Beggs-Brill")]
    BeggsBrill,
    #[serde(rename = "CHAOS")]
    Chaos,
    #[serde(rename = "Dukler")]
    Dukler,
    #[serde(rename = "Duns-Ros")]
    DunsRos,
    #[serde(rename = "Fancher-Brown")]
    FancherBrown,
    #[serde(rename = "GOAT")]
    Goat,
    #[serde(rename = "Gray")]
    Gray,
    #[serde(rename = "Griffith-Wallis")]
    GriffithWallis,
    #[serde(rename = "Hagedorn-Slug")]
    HagedornSlug,
    #[serde(rename = "KISS")]
    Kiss,
    #[serde(rename = "Mist")]
    Mist,
    #[serde(rename = "ml_tuned")]
    MlTuned,
    #[serde(rename = "Mukherjee-Brill")]
    MukherjeeBrill,
    #[serde(rename = "Poettmann-Carpenter")]
    PoettmannCarpenter,
    #[default]
    #[serde(rename = "Default")]
    Default,
    #[serde(rename = "QC-high")]
    QcHigh,
    #[serde(rename = "QC-low")]
    QcLow,
    #[serde(rename = "SinglePhaseGas")]
    SinglePhaseGas,
    #[serde(rename = "SUPREME")]
    Supreme,
    #[serde(rename = "TRICKLE")]
    Trickle,
}

/// What the gas rate given to a pipe tool counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GasRateBasis {
    /// Gas beyond what the oil holds in solution at the fluid's
    /// `dissolved_gas_ratio`.
    #[serde(rename = "free")]
    Free,
    /// All the gas produced with the oil, as a test separator measures it.
    /// The oil then carries gas ÷ oil in place of the fluid's
    /// `dissolved_gas_ratio`.
    #[serde(rename = "produced")]
    Produced,
}

/// Heater/cooler operating mode, spelt as the network `heater_cooler_data.mode`.
/// Every mode closes the energy balance Q = ṁ·cp·(T_out − T_in) on the stream's
/// mass rate and mass-weighted heat capacity at the inlet state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HeaterCoolerModeName {
    /// `heat_duty` is given and the outlet temperature follows.
    #[serde(rename = "fixed_duty")]
    FixedDuty,
    /// `outlet_temperature` is given and the duty follows.
    #[serde(rename = "fixed_outlet_temperature")]
    FixedOutletTemperature,
    /// The outlet sits `approach_temperature` short of `utility_temperature`:
    /// above it for a cooler, below it for a heater, and never past the inlet
    /// temperature.
    #[serde(rename = "approach_temperature")]
    ApproachTemperature,
    /// ε-NTU against an isothermal utility at `utility_temperature` with
    /// conductance `ua`: T_out = T_in + (T_util − T_in)·(1 − exp(−UA/(ṁ·cp))).
    #[serde(rename = "ua")]
    Ua,
}

/// Hydrate thermodynamics. `vdwp_combined` runs both structures and reports the
/// warmer, controlling envelope; the single-structure variants force one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum HydrateModelName {
    /// Tier-1 screening correlation from gas specific gravity.
    #[serde(rename = "towler_mokhatab")]
    TowlerMokhatab,
    /// van der Waals-Platteeuw + Parrish-Prausnitz, structure I.
    #[serde(rename = "vdwp_si")]
    VdwpSi,
    /// Structure II — lifted by even ~1% propane.
    #[serde(rename = "vdwp_sii")]
    VdwpSii,
    /// Both structures, warmer envelope wins. Default.
    #[default]
    #[serde(rename = "vdwp_combined")]
    VdwpCombined,
}

/// Thermodynamic hydrate inhibitor. The field abbreviations are the wire values;
/// the full chemical names and the upper-case spellings are accepted as aliases
/// so hand-written payloads keep working.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum InhibitorName {
    #[serde(rename = "methanol")]
    Methanol,
    #[serde(rename = "meg")]
    Meg,
    #[serde(rename = "deg")]
    Deg,
    #[serde(rename = "teg")]
    Teg,
}

/// The coefficient `match_parameters` fits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MatchTargetName {
    /// The `pi` model's productivity index.
    #[serde(rename = "productivity_index")]
    ProductivityIndex,
    /// Mechanical skin of a `darcy` or `fetkovich` model.
    #[serde(rename = "skin")]
    Skin,
    /// A and B of the `forchheimer_ab` gas deliverability equation.
    #[serde(rename = "forchheimer_ab")]
    ForchheimerAb,
    /// A and B of the `fetkovich_ab` oil deliverability equation.
    #[serde(rename = "fetkovich_ab")]
    FetkovichAb,
}

/// End of a pipe: `top` is the end the pipe angle points towards, `bottom`
/// the end it is measured from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PipeEnd {
    #[serde(rename = "top")]
    Top,
    #[serde(rename = "bottom")]
    Bottom,
}

/// Critical-property correlation for a pseudo-component.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum PseudoCriticalMethodName {
    /// Kesler and Lee (1976) critical temperature and pressure from the
    /// specific gravity and boiling point. Default.
    #[default]
    #[serde(rename = "kesler_lee")]
    KeslerLee,
    /// Twu (1984) perturbation from the n-alkane reference, from the specific
    /// gravity and boiling point.
    #[serde(rename = "twu")]
    Twu,
    /// Sancet critical temperature and pressure from the molecular weight
    /// alone.
    #[serde(rename = "sancet")]
    Sancet,
}

/// Saturation-point algorithm.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum SaturationAlgorithmName {
    /// Wilson-seeded successive substitution with a Newton update on the
    /// unknown pressure or temperature. Fast; can fail near the critical
    /// point and in retrograde regions. A composition with a component whose
    /// acentric factor exceeds 0.9 is moved to `envelope` automatically.
    /// Default.
    #[default]
    #[serde(rename = "classical")]
    Classical,
    /// Simultaneous Newton with an analytic Jacobian, well conditioned as the
    /// K-values approach one. Falls back to `classical` if it fails.
    #[serde(rename = "bell_jaeger")]
    BellJaeger,
    /// Runs the classical method from several seeds (Wilson, inverse Wilson,
    /// a pressure scan) and keeps the best. About five times the classical
    /// cost.
    #[serde(rename = "multi_start")]
    MultiStart,
    /// Traces the phase envelope and interpolates at the target, taking the
    /// upper dew point where there are two (lean condensates). Most robust;
    /// about fifty times the classical cost.
    #[serde(rename = "envelope")]
    Envelope,
}

/// Which saturation boundary to locate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum SaturationBoundaryName {
    /// Bubble point: the feed is liquid and an incipient vapour appears.
    /// Default.
    #[default]
    #[serde(rename = "bubble")]
    Bubble,
    /// Dew point: the feed is vapour and an incipient liquid appears.
    #[serde(rename = "dew")]
    Dew,
}

/// Minerals the scale screen covers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScaleMineralName {
    #[serde(rename = "calcite")]
    Calcite,
    #[serde(rename = "aragonite")]
    Aragonite,
    #[serde(rename = "siderite")]
    Siderite,
    #[serde(rename = "barite")]
    Barite,
    #[serde(rename = "celestite")]
    Celestite,
    #[serde(rename = "gypsum")]
    Gypsum,
    #[serde(rename = "anhydrite")]
    Anhydrite,
    #[serde(rename = "halite")]
    Halite,
}

/// Slip model for the Sachdeva choke model: how the gas-liquid velocity ratio
/// at the choke inlet is estimated.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SlipModelName {
    #[serde(rename = "no_slip")]
    NoSlip,
    #[serde(rename = "gromles")]
    Gromles,
    #[serde(rename = "hydro")]
    Hydro,
    #[serde(rename = "constant_slip")]
    ConstantSlip,
    #[serde(rename = "fauske")]
    Fauske,
    #[serde(rename = "moddy")]
    Moddy,
    #[serde(rename = "simpson")]
    Simpson,
    #[serde(rename = "thom")]
    Thom,
    #[serde(rename = "baroczy")]
    Baroczy,
    #[serde(rename = "lockhart_martenelli")]
    LockhartMartenelli,
}

/// Whether the machine compresses or expands the gas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TurboModeName {
    /// Compressor (default).
    #[serde(rename = "compressor")]
    Compressor,
    /// Expander / turbine. Only centrifugal and axial machines expand.
    #[serde(rename = "expander")]
    Expander,
}

/// Activity model for the Tier-3 wax SLE flash.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum WaxActivityModelName {
    /// Regular-solution theory with Won solubility parameters. Default.
    #[default]
    #[serde(rename = "regular_solution")]
    RegularSolution,
    /// Unit activity coefficients, which reduces the flash to the Won
    /// ideal solid solution.
    #[serde(rename = "ideal")]
    Ideal,
}

/// Wax appearance model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum WaxModelName {
    /// Tier-1 correlation from a C7+ characterisation. Default.
    #[default]
    #[serde(rename = "screening")]
    Screening,
    /// Tier-2 Won (1986) multi-solid SLE.
    #[serde(rename = "won")]
    Won,
    /// Tier-3 non-ideal solid-liquid equilibrium flash.
    #[serde(rename = "sle")]
    Sle,
}

/// Arguments for [`GraphSolve::adjust_composition_to_gor`](crate::GraphSolve::adjust_composition_to_gor).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AdjustCompositionToGorParams {
    /// Feed mole fractions, one per component, summing to 1
    pub mole_fractions: Vec<f64>,
    /// Target surface GOR in Sm³/Sm³ (SI, as everywhere else on this server).
    /// Convert from scf/bbl with `convert_units` first if needed.
    pub target_gor: f64,
    /// Binary interaction coefficient overrides; each replaces the value of its
    /// pair and the other pairs keep the database or correlation value
    #[serde(skip_serializing_if = "Option::is_none")]
    pub binary_interactions: Option<Vec<serde_json::Value>>,
    /// Component names: built-in database names in any case (see
    /// list_eos_components) or the short codes C1, C2, C3, iC4, nC4, iC5, nC5, N2,
    /// CO2, H2S, H2O, O2, H2, Ar. An unknown name is an error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub component_names: Option<Vec<String>>,
    /// Full component definitions (alternative to component_names)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub components: Option<Vec<serde_json::Value>>,
    /// Cubic equation of state (default PengRobinson)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eos_model: Option<EosModelName>,
    /// Separator stage pressures in MPa, one per temperature (default: one stage at
    /// 0.101325 MPa)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub separator_pressures_mpa: Option<Vec<f64>>,
    /// Separator stage temperatures in K for the surface flash (default: one stage
    /// at 288.71 K). Give with separator_pressures_mpa.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub separator_temperatures_k: Option<Vec<f64>>,
}

/// Arguments for [`GraphSolve::adjust_composition_to_phase_ratio`](crate::GraphSolve::adjust_composition_to_phase_ratio).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AdjustCompositionToPhaseRatioParams {
    /// Feed mole fractions, one per component, summing to 1
    pub mole_fractions: Vec<f64>,
    /// Pressure in MPa
    pub pressure_mpa: f64,
    /// Target in-situ GOR in m3/m3
    pub target_gor: f64,
    /// Temperature in Kelvin
    pub temperature_k: f64,
    /// Binary interaction coefficient overrides; each replaces the value of its
    /// pair and the other pairs keep the database or correlation value
    #[serde(skip_serializing_if = "Option::is_none")]
    pub binary_interactions: Option<Vec<serde_json::Value>>,
    /// Component names: built-in database names in any case (see
    /// list_eos_components) or the short codes C1, C2, C3, iC4, nC4, iC5, nC5, N2,
    /// CO2, H2S, H2O, O2, H2, Ar. An unknown name is an error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub component_names: Option<Vec<String>>,
    /// Full component definitions (alternative to component_names)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub components: Option<Vec<serde_json::Value>>,
    /// Cubic equation of state (default PengRobinson)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eos_model: Option<EosModelName>,
}

/// Arguments for [`GraphSolve::aggregate_type_well`](crate::GraphSolve::aggregate_type_well).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AggregateTypeWellParams {
    /// Type-well request as a JSON string: `{ "wells": \[{ "eur"? | "decline"? |
    /// "history"?, "normalization_value"? }, ...\], "horizon"?, "economic_limit"?,
    /// "max_life"?, "normalize_to"?, "percentiles"?: \[10,50,90\], "program"?: {
    /// "n_wells", "iterations"?, "seed"? } }`.
    pub type_well_json: serde_json::Value,
}

/// Arguments for [`GraphSolve::allocate_production`](crate::GraphSolve::allocate_production).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AllocateProductionParams {
    /// Same network payload accepted by `solve_network` (object or JSON string).
    /// Every source is tagged; the solved flow must have no loops.
    pub network_json: serde_json::Value,
}

/// Arguments for [`GraphSolve::analyse_turbo_performance`](crate::GraphSolve::analyse_turbo_performance).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AnalyseTurboPerformanceParams {
    /// The measured points.
    pub points: Vec<serde_json::Value>,
    /// GERG gas CO2 mole fraction (default 0).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub co2_fraction: Option<f64>,
    /// Compositional gas, in place of the GERG gas.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub composition: Option<serde_json::Value>,
    /// GERG gas molecular weight in g/mol (default 20.279).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gas_molecular_weight: Option<f64>,
    /// GERG gas H2S mole fraction (default 0).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub h2s_fraction: Option<f64>,
    /// Path methods to compare (default \["huntington_3point"\]): ideal_gas_exact,
    /// schultz, sandberg_colby_endpoint, huntington_2point, huntington_3point,
    /// huntington_4point, reference_2017, reference_1985, hundseid_small_stage,
    /// improved_hundseid, sandberg_colby_multistep, taher_evans_cubic,
    /// sandberg_colby_huntington_weyermann. The first one fits the map.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub methods: Option<Vec<String>>,
    /// Compressor (default) or expander.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<TurboModeName>,
    /// GERG gas N2 mole fraction (default 0).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub n2_fraction: Option<f64>,
}

/// Arguments for [`GraphSolve::analyze_material_balance`](crate::GraphSolve::analyze_material_balance).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AnalyzeMaterialBalanceParams {
    /// Analysis request as a JSON string, by `method`:  - `history`: `{reservoir}`,
    /// the field as `run_material_balance`   takes it, with a measured
    /// `reservoir_pressure` on two or more   points of a history. Returns per zone
    /// a `table` of columns at the   measured pressures and the `lines` that fit
    /// them. - `gas_pz`: `{gp, p_over_z}`. - `overpressured_gas_pz`: `{gp,
    /// pressure, p_over_z,   effective_compressibility, initial_pressure?}`. -
    /// `roach`: `{gp, pressure, p_over_z, initial_pressure?,  
    /// initial_p_over_z?}`. - `cole`: `{gp, f, eg}`. - `havlena_odeh`: `{f, et}`. - `campbell`: `{f,
    /// et}`. - `gas_cap`: `{f, eo, eg, efw?}`. - `water_drive`: `{f, et, we}`.
    /// Columns are arrays of equal length in any consistent units.
    pub analysis_json: serde_json::Value,
}

/// Arguments for [`GraphSolve::calculate_aquifer_influx`](crate::GraphSolve::calculate_aquifer_influx).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CalculateAquiferInfluxParams {
    /// Aquifer request as a JSON string: `{ "model": "fetkovich" | "carter_tracy" |
    /// "van_everdingen_hurst", <model params>, "time": \[...\], "pressure": \[...\]
    /// }`.
    pub aquifer_json: serde_json::Value,
}

/// Arguments for [`GraphSolve::calculate_choke_pressure_drop`](crate::GraphSolve::calculate_choke_pressure_drop).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CalculateChokePressureDropParams {
    /// Choke diameter in meters
    pub choke_diameter: f64,
    /// Inlet pressure in MPa
    pub inlet_pressure: f64,
    /// Inlet temperature in Kelvin
    pub inlet_temperature: f64,
    /// Compositional stream in place of the black-oil rates and properties:
    /// components, mole fractions, a cubic equation of state and `mass_rate`
    /// (kg/s). The choke is then the compositional choke edge's: Sachdeva's model
    /// for every slip model, with the network's default pressure recovery, so
    /// `pipe_diameter_ratio` and `perry_multiplier` do not apply.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub composition: Option<serde_json::Value>,
    /// Choke discharge coefficient Cd, in (0, 1\] (default: 0.68441971). The mass
    /// rate at a given pressure ratio is proportional to Cd.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discharge_coefficient: Option<f64>,
    /// Dissolved gas-oil ratio in Sm3/Sm3 (default: 90)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dissolved_gas_ratio: Option<f64>,
    /// Gas molecular weight in g/mol (default: 19.83)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gas_mw: Option<f64>,
    /// Free gas rate in Sm3/day at standard conditions. The oil carries oil_rate ×
    /// dissolved_gas_ratio in solution on top of it, so subtract that from a total
    /// produced gas rate.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gas_rate: Option<f64>,
    /// Oil density in kg/m3 (default: 850)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oil_density: Option<f64>,
    /// Oil rate in Sm3/day
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oil_rate: Option<f64>,
    /// Exponent m of the pressure recovery downstream of the vena contracta, p_out
    /// = p_in - (p_in - p_vc)(1 - (d/D)^m) with p_vc the vena-contracta pressure;
    /// positive (default: 2.99996817)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub perry_multiplier: Option<f64>,
    /// Upstream pipe inner diameter divided by the choke diameter, D/d, greater
    /// than 1 (default: 5.46554744). Sets how much of the pressure drop to the vena
    /// contracta is recovered downstream.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pipe_diameter_ratio: Option<f64>,
    /// Slip model (default: hydro)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slip_model: Option<SlipModelName>,
    /// Water rate in Sm3/day
    #[serde(skip_serializing_if = "Option::is_none")]
    pub water_rate: Option<f64>,
    /// Water salinity in ppm (default: 0)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub water_salinity: Option<f64>,
}

/// Arguments for [`GraphSolve::calculate_choke_size`](crate::GraphSolve::calculate_choke_size).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CalculateChokeSizeParams {
    /// Target downstream pressure in MPa (must be < upstream_pressure)
    pub downstream_pressure: f64,
    /// Free gas rate in Sm3/day — gas above bubble point (may be 0)
    pub free_gas_rate: f64,
    /// Oil rate in Sm3/day (may be 0 if no oil)
    pub oil_rate: f64,
    /// Inlet pressure in MPa
    pub upstream_pressure: f64,
    /// Inlet temperature in Kelvin
    pub upstream_temperature: f64,
    /// Water rate in Sm3/day (may be 0 if no water)
    pub water_rate: f64,
    /// Choke discharge coefficient Cd, in (0, 1\] (default: 0.68441971). The mass
    /// rate at a given pressure ratio is proportional to Cd.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discharge_coefficient: Option<f64>,
    /// Dissolved GOR of oil phase in Sm3/Sm3 (default: 90)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dissolved_gor: Option<f64>,
    /// Gas molecular weight in g/mol — applies to both free gas and dissolved gas
    /// (default: 20.279)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gas_mw: Option<f64>,
    /// Stock-tank oil density in kg/m3 (default: 850)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oil_density: Option<f64>,
    /// Exponent m of the pressure recovery downstream of the vena contracta, p_out
    /// = p_in - (p_in - p_vc)(1 - (d/D)^m) with p_vc the vena-contracta pressure;
    /// positive (default: 2.99996817)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub perry_multiplier: Option<f64>,
    /// Upstream pipe inner diameter divided by the choke diameter, D/d, greater
    /// than 1 (default: 5.46554744). Sets how much of the pressure drop to the vena
    /// contracta is recovered downstream.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pipe_diameter_ratio: Option<f64>,
    /// Slip model (default: hydro)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slip_model: Option<SlipModelName>,
    /// Water salinity in ppm (default: 0)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub water_salinity: Option<f64>,
}

/// Arguments for [`GraphSolve::calculate_compression_train`](crate::GraphSolve::calculate_compression_train).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CalculateCompressionTrainParams {
    /// The suction gas: components, mole fractions, cubic equation of state and
    /// `mass_rate` (kg/s, required).
    pub composition: serde_json::Value,
    /// Train suction pressure in MPa
    pub inlet_pressure: f64,
    /// Train suction temperature in Kelvin
    pub inlet_temperature: f64,
    /// The stages in flow order.
    pub stages: Vec<serde_json::Value>,
}

/// Arguments for [`GraphSolve::calculate_compressor`](crate::GraphSolve::calculate_compressor).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CalculateCompressorParams {
    /// Inlet pressure in MPa
    pub inlet_pressure: f64,
    /// Inlet temperature in Kelvin
    pub inlet_temperature: f64,
    /// Pressure ratio (outlet/inlet, must be > 1.0)
    pub pressure_ratio: f64,
    /// Compositional stream in place of `fluid`: components, mole fractions, cubic
    /// equation of state and `mass_rate` (kg/s), which sets the flow.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub composition: Option<serde_json::Value>,
    /// Black-oil fluid: `gas_rate` (Sm3/day) sets the mass flow and `gas_mw` the
    /// dry GERG-2008 gas. Give this or `composition`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fluid: Option<serde_json::Value>,
    /// Isentropic efficiency (0–1), in place of `polytropic_efficiency`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub isentropic_efficiency: Option<f64>,
    /// Mechanical efficiency (0–1, default: 0.95)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mechanical_efficiency: Option<f64>,
    /// Path method (default huntington_3point): ideal_gas_exact, schultz
    /// (compressor only), sandberg_colby_endpoint, huntington_2point,
    /// huntington_3point, huntington_4point, reference_2017, reference_1985,
    /// hundseid_small_stage, improved_hundseid, sandberg_colby_multistep,
    /// taher_evans_cubic, sandberg_colby_huntington_weyermann.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
    /// Polytropic efficiency (0–1, default: 0.75). This is the native parameter of
    /// the turbo centrifugal model. The result reports both the polytropic and the
    /// back-computed isentropic efficiency.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub polytropic_efficiency: Option<f64>,
}

/// Arguments for [`GraphSolve::calculate_corrosion_rate`](crate::GraphSolve::calculate_corrosion_rate).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CalculateCorrosionRateParams {
    /// Local total pressure in MPa
    pub pressure: f64,
    /// Local temperature in K
    pub temperature: f64,
    /// Bicarbonate concentration \[mol/L\] — NORSOK in-situ pH
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bicarbonate_molar: Option<f64>,
    /// CO2 mole fraction in the gas phase
    #[serde(skip_serializing_if = "Option::is_none")]
    pub co2_mole_fraction: Option<f64>,
    /// Design life \[years\], to report a wall-thickness allowance
    #[serde(skip_serializing_if = "Option::is_none")]
    pub design_life_years: Option<f64>,
    /// Internal diameter \[m\] — NORSOK shear
    #[serde(skip_serializing_if = "Option::is_none")]
    pub diameter: Option<f64>,
    /// Glycol concentration \[wt %\] — NORSOK mitigation
    #[serde(skip_serializing_if = "Option::is_none")]
    pub glycol_wt_pct: Option<f64>,
    /// H2S mole fraction in the gas phase
    #[serde(skip_serializing_if = "Option::is_none")]
    pub h2s_mole_fraction: Option<f64>,
    /// Corrosion-inhibitor efficiency \[%\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inhibitor_efficiency_pct: Option<f64>,
    /// Ionic strength \[mol/L\] — NORSOK in-situ pH
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ionic_strength_molar: Option<f64>,
    /// Mixture density \[kg/m3\] — NORSOK shear
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mixture_density: Option<f64>,
    /// Mixture velocity \[m/s\] — NORSOK shear
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mixture_velocity: Option<f64>,
    /// Mixture viscosity \[Pa.s\] — NORSOK shear
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mixture_viscosity: Option<f64>,
    /// Corrosion rate model (default de_waard_lotz)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<CorrosionModelName>,
    /// In-situ pH — NORSOK. Computed from the carbonate equilibrium when omitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ph: Option<f64>,
    /// Absolute roughness \[m\] — NORSOK shear (default 4.5e-5)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub roughness: Option<f64>,
    /// Wall shear stress \[Pa\] — NORSOK. Computed from the flow state below when
    /// omitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shear_stress_pa: Option<f64>,
}

/// Arguments for [`GraphSolve::calculate_critical_point`](crate::GraphSolve::calculate_critical_point).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CalculateCriticalPointParams {
    /// Mole fractions, one per component, summing to 1
    pub mole_fractions: Vec<f64>,
    /// Binary interaction coefficient overrides; each replaces the value of its
    /// pair and the other pairs keep the database or correlation value
    #[serde(skip_serializing_if = "Option::is_none")]
    pub binary_interactions: Option<Vec<serde_json::Value>>,
    /// Component names: built-in database names in any case (see
    /// list_eos_components) or the short codes C1, C2, C3, iC4, nC4, iC5, nC5, N2,
    /// CO2, H2S, H2O, O2, H2, Ar. An unknown name is an error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub component_names: Option<Vec<String>>,
    /// Full component definitions (alternative to component_names)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub components: Option<Vec<serde_json::Value>>,
    /// Cubic equation of state (default PengRobinson)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eos_model: Option<EosModelName>,
}

/// Arguments for [`GraphSolve::calculate_erosional_velocity`](crate::GraphSolve::calculate_erosional_velocity).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CalculateErosionalVelocityParams {
    /// Fluid configuration: phase rates in Sm3/day and the PVT inputs
    pub fluid: serde_json::Value,
    /// Pipe inner diameter in meters
    pub pipe_diameter: f64,
    /// Pressure in MPa
    pub pressure: f64,
    /// Temperature in Kelvin
    pub temperature: f64,
    /// API RP 14E C-factor (default 100), in the standard's customary units
    /// (ft/s)(lb/ft3)^0.5, which is why the SI limit is 1.22 C / sqrt(rho_mix). By
    /// service class: 100 continuous service in carbon steel, 125 intermittent
    /// service, 150 solids-free inhibited or corrosion-resistant-alloy service; 30
    /// to 50 for sand-bearing production.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub c_factor: Option<f64>,
}

/// Arguments for [`GraphSolve::calculate_esp_drive`](crate::GraphSolve::calculate_esp_drive).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CalculateEspDriveParams {
    /// The drive, as a network drive node's `drive_data` without `driven`.
    /// `setting` and `motor.rated_speed` are required here.
    pub drive: serde_json::Value,
    /// Shaft power the driven machine demands, in W.
    pub shaft_power: f64,
    /// The liquid past the motor. Omitted: no cooling velocity or housing
    /// temperature.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coolant: Option<serde_json::Value>,
    /// Drive frequency in Hz, replacing the drive's own setting.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frequency: Option<f64>,
    /// Temperature of the stream at the motor in K (default 350), for the cable
    /// resistance and the cooling.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub intake_temperature: Option<f64>,
}

/// Arguments for [`GraphSolve::calculate_fluid_properties`](crate::GraphSolve::calculate_fluid_properties).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CalculateFluidPropertiesParams {
    /// Fluid properties configuration
    pub fluid_properties: serde_json::Value,
    /// Pressure in MPa (valid range: 0.1 to 150)
    pub pressure: f64,
    /// Temperature in Kelvin (valid range: 273.15 to 500, the correlation range)
    pub temperature: f64,
}

/// Arguments for [`GraphSolve::calculate_gas_dew_point`](crate::GraphSolve::calculate_gas_dew_point).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CalculateGasDewPointParams {
    /// Condensate-gas ratio \[STB/MMscf\], the oilfield unit the Ahmadi correlation
    /// is defined in. The earlier name condensate_gas_ratio is still accepted.
    pub condensate_gas_ratio_stb_per_mmscf: f64,
    /// Gas specific gravity (air = 1.0)
    pub gas_gravity: f64,
    /// Oil API gravity
    pub oil_api_gravity: f64,
    /// Temperature in Kelvin
    pub temperature: f64,
}

/// Arguments for [`GraphSolve::calculate_heater_cooler`](crate::GraphSolve::calculate_heater_cooler).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CalculateHeaterCoolerParams {
    /// Inlet pressure in MPa
    pub inlet_pressure: f64,
    /// Inlet temperature in Kelvin
    pub inlet_temperature: f64,
    /// Operating mode
    pub mode: HeaterCoolerModeName,
    /// Approach to the utility temperature in Kelvin for approach_temperature
    #[serde(skip_serializing_if = "Option::is_none")]
    pub approach_temperature: Option<f64>,
    /// Compositional stream in place of `fluid`: components, mole fractions and a
    /// cubic equation of state, with `mass_rate` (kg/s). The energy balance is on
    /// the EOS enthalpy, so condensation and boiling count.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub composition: Option<serde_json::Value>,
    /// Fluid configuration Give this or `composition`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fluid: Option<serde_json::Value>,
    /// Heat duty in W for fixed_duty (positive heats, negative cools)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub heat_duty: Option<f64>,
    /// Duty rating in W (> 0). Caps |duty| in every mode but fixed_duty; the outlet
    /// temperature then follows the capped duty.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_duty: Option<f64>,
    /// Outlet temperature in Kelvin for fixed_outlet_temperature
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outlet_temperature: Option<f64>,
    /// Pressure drop across the heater/cooler in MPa (default: 0), the same unit as
    /// a network heater_cooler edge's `heater_cooler_data.pressure_drop`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pressure_drop: Option<f64>,
    /// Overall conductance UA in W/K for ua (> 0)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ua: Option<f64>,
    /// Utility (cooling water, steam, refrigerant) temperature in Kelvin for
    /// approach_temperature and ua
    #[serde(skip_serializing_if = "Option::is_none")]
    pub utility_temperature: Option<f64>,
}

/// Arguments for [`GraphSolve::calculate_hydrate_temperature`](crate::GraphSolve::calculate_hydrate_temperature).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CalculateHydrateTemperatureParams {
    /// Gas specific gravity (air = 1.0). Accepted from 0.5 to 1.5; the
    /// correlation's typical natural-gas range is about 0.55 to 0.95.
    pub gas_gravity: f64,
    /// Pressure in MPa
    pub pressure: f64,
    /// CO2 mole fraction. Echoed but not applied: the Towler-Mokhatab correlation
    /// has no acid-gas term, so CO2 acts only through gas_gravity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub co2_mole_fraction: Option<f64>,
    /// H2S mole fraction. Echoed but not applied: the Towler-Mokhatab correlation
    /// has no acid-gas term, so H2S acts only through gas_gravity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub h2s_mole_fraction: Option<f64>,
}

/// Arguments for [`GraphSolve::calculate_hydrocyclone`](crate::GraphSolve::calculate_hydrocyclone).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CalculateHydrocycloneParams {
    /// What is prescribed: kind `rating`, `pressure_driven` or
    /// `flow_with_outlet_pressures`
    pub boundary: serde_json::Value,
    /// Identifier of the calibration record the coefficients come from
    pub calibration_id: String,
    /// Dispersed species with their size distributions, on a `mass_fractions` or
    /// `volume_fractions` basis; the carrier water is the remainder
    pub feed: serde_json::Value,
    /// Reference liner geometry; `liner_count` identical liners share the feed
    pub geometry: serde_json::Value,
    /// Identifier of the liner geometry the coefficients were fitted to
    pub geometry_id: String,
    /// Calibrated loss coefficients k_c (inlet), k_o (overflow), k_u (underflow)
    pub hydraulics: serde_json::Value,
    /// Separation model: kind `correlation` (corrected grade curve with a `fixed`
    /// or `stokes_scaled` cut) or `mechanistic` (prescribed swirl, terminal slip
    /// and plug-flow transit through the body segments)
    pub mode: serde_json::Value,
    /// Fluid properties at the operating state
    pub properties: serde_json::Value,
    /// Tolerances and iteration limits; defaults when absent
    #[serde(skip_serializing_if = "Option::is_none")]
    pub numerics: Option<serde_json::Value>,
    /// Calibrated operating ranges. Absent, the result is marked unvalidated
    #[serde(skip_serializing_if = "Option::is_none")]
    pub validity_envelope: Option<serde_json::Value>,
}

/// Arguments for [`GraphSolve::calculate_isenthalpic_temperature`](crate::GraphSolve::calculate_isenthalpic_temperature).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CalculateIsenthalpicTemperatureParams {
    /// Inlet pressure in MPa
    pub inlet_pressure: f64,
    /// Inlet temperature in Kelvin
    pub inlet_temperature: f64,
    /// Outlet pressure in MPa (must be < inlet_pressure)
    pub outlet_pressure: f64,
    /// Compositional stream in place of `fluid`: components, mole fractions and a
    /// cubic equation of state. The outlet temperature comes from an EOS PH flash;
    /// `mass_rate` is not used.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub composition: Option<serde_json::Value>,
    /// Fluid configuration Give this or `composition`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fluid: Option<serde_json::Value>,
}

/// Arguments for [`GraphSolve::calculate_jt_valve`](crate::GraphSolve::calculate_jt_valve).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CalculateJtValveParams {
    /// Inlet pressure in MPa
    pub inlet_pressure: f64,
    /// Inlet temperature in Kelvin
    pub inlet_temperature: f64,
    /// Pressure drop across the valve in MPa (positive value), the same unit as a
    /// network jt_valve edge's `jt_valve_data.pressure_drop`
    pub pressure_drop: f64,
    /// Compositional stream in place of `fluid`: components, mole fractions and a
    /// cubic equation of state. The outlet temperature comes from an EOS PH flash;
    /// `mass_rate` is not used.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub composition: Option<serde_json::Value>,
    /// Fluid configuration Give this or `composition`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fluid: Option<serde_json::Value>,
}

/// Arguments for [`GraphSolve::calculate_mmp`](crate::GraphSolve::calculate_mmp).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CalculateMmpParams {
    /// Experiment configuration as a JSON object (or string): `composition` and
    /// then `input` (CCE, DLE, CVD, separator, swelling, gas depletion), `options`
    /// (the MMP tools) or `cases` (the regression suite). The composition is either
    /// a full composition (components with critical_pressure in MPa,
    /// binary_interactions, separation stages) or `{ "component_names": \[...\],
    /// "eos_model"?: ..., "binary_interactions"?: \[...\] }`, where each entry is a
    /// database name, a short code such as "C1", or a pseudo-component `{ "name",
    /// "molecular_weight", "specific_gravity", "boiling_point" }` (any two of the
    /// three).
    pub experiment_json: serde_json::Value,
}

/// Arguments for [`GraphSolve::calculate_mpfm_allocation`](crate::GraphSolve::calculate_mpfm_allocation).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CalculateMpfmAllocationParams {
    /// MPFM allocation configuration as a JSON object (or string): the
    /// `composition` (full, or `{ "component_names": \[...\] }`), reservoir
    /// `mole_fractions`, line `pressure_mpa` (MPa, with optional
    /// `pressure_offset_mpa`) and `temperature` (K), the meter's gas volume
    /// fraction `gvf`, in-situ water cut `wc_insitu` (fractions), and its reported
    /// phase densities `rho_gas_reported`, `rho_oil_reported`, `rho_water_reported`
    /// (kg/m3). Mass rates are kg/h and standard rates Sm3/h.
    pub allocation_json: serde_json::Value,
}

/// Arguments for [`GraphSolve::calculate_multistage_compressor`](crate::GraphSolve::calculate_multistage_compressor).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CalculateMultistageCompressorParams {
    /// Inlet pressure in MPa.
    pub inlet_pressure: f64,
    /// Inlet temperature in Kelvin.
    pub inlet_temperature: f64,
    /// Compression stages, in order.
    pub stages: Vec<serde_json::Value>,
    /// Compositional stream in place of `fluid`: components, mole fractions, cubic
    /// equation of state and `mass_rate` (kg/s), which sets the flow.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub composition: Option<serde_json::Value>,
    /// Black-oil fluid: `gas_rate` (Sm3/day) sets the mass flow and `gas_mw` the
    /// dry GERG-2008 gas. Give this or `composition`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fluid: Option<serde_json::Value>,
    /// Inter-stage cooler pressure drop in MPa (default: 0).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub intercool_pressure_drop: Option<f64>,
    /// Inter-stage cooler target temperature in Kelvin (applied between stages when
    /// set; omit for an uncooled train).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub intercool_temperature: Option<f64>,
    /// Mechanical efficiency (0-1, default: 0.95).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mechanical_efficiency: Option<f64>,
    /// Path method (default huntington_3point): ideal_gas_exact, schultz
    /// (compressor only), sandberg_colby_endpoint, huntington_2point,
    /// huntington_3point, huntington_4point, reference_2017, reference_1985,
    /// hundseid_small_stage, improved_hundseid, sandberg_colby_multistep,
    /// taher_evans_cubic, sandberg_colby_huntington_weyermann.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
}

/// Arguments for [`GraphSolve::calculate_nodal_analysis`](crate::GraphSolve::calculate_nodal_analysis).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CalculateNodalAnalysisParams {
    /// The well's inflow model: the same object as the `inflow_model` of
    /// `generate_ipr_curve` (`inflow_model_id`, `ipr_model`, `reservoir_pressure`,
    /// `reservoir_temperature`, `fluid`, ...). Its `fluid` also sets the PVT of the
    /// VLP; the four fluid fields below override it.
    pub ipr: serde_json::Value,
    /// Tubing inner diameter in meters
    pub tubing_diameter: f64,
    /// Tubing length along the hole (measured length, not vertical depth) in
    /// meters, from the wellhead to the inflow node. The vertical depth is
    /// tubing_length·cos(tubing_angle).
    pub tubing_length: f64,
    /// Absolute tubing roughness in meters
    pub tubing_roughness: f64,
    /// Wellhead back-pressure in MPa
    pub wellhead_pressure: f64,
    /// Wellhead temperature in Kelvin; also the surrounding temperature of the
    /// tubing for heat loss.
    pub wellhead_temperature: f64,
    /// Dissolved gas-oil ratio in Sm3/Sm3 for the VLP; overrides
    /// `ipr.fluid.dissolved_gas_ratio`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dissolved_gas_ratio: Option<f64>,
    /// Multiphase flow correlation for the VLP (default: "KISS").
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flow_correlation: Option<FlowCorrelationName>,
    /// Gas molecular weight in g/mol for the VLP; overrides
    /// `ipr.fluid.reference_gas_mw`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gas_mw: Option<f64>,
    /// Stock-tank oil density in kg/m3 for the VLP; overrides
    /// `ipr.fluid.reference_oil_density`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oil_density: Option<f64>,
    /// Tubing inclination from vertical in degrees (default: 0 = vertical)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tubing_angle: Option<f64>,
    /// Water salinity in ppm for the VLP; overrides `ipr.fluid.salinity`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub water_salinity: Option<f64>,
}

/// Arguments for [`GraphSolve::calculate_phase_cuts`](crate::GraphSolve::calculate_phase_cuts).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CalculatePhaseCutsParams {
    /// Volumetric gas rate (omit or set to 0 if no gas)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gas_rate: Option<f64>,
    /// Unit for gas rate (default: "Sm3/day"). Accepts any flow-rate unit: MMSCFD,
    /// kSm3/day, MSCFD, etc.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gas_unit: Option<String>,
    /// Volumetric oil rate (omit or set to 0 if no oil)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oil_rate: Option<f64>,
    /// Unit for oil rate (default: "Sm3/day"). Accepts: BOPD, bbl/d, Sm3/day,
    /// m3/day, etc.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oil_unit: Option<String>,
    /// Volumetric water rate (omit or set to 0 if no water)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub water_rate: Option<f64>,
    /// Unit for water rate (default: "Sm3/day"). Accepts: BWPD, bbl/d, Sm3/day,
    /// m3/day, etc.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub water_unit: Option<String>,
}

/// Arguments for [`GraphSolve::calculate_pipe_traverse`](crate::GraphSolve::calculate_pipe_traverse).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CalculatePipeTraverseParams {
    /// Pipe angle from vertical in degrees, measured from the bottom end to the top
    /// end (0=vertical, 90=horizontal). Flow enters at `flow_boundary`: with the
    /// default "top", 0 is vertical downflow and 180 vertical upflow; with
    /// "bottom", 0 is vertical upflow.
    pub angle: f64,
    /// Pipe inner diameter in meters
    pub diameter: f64,
    /// Gas rate in Sm3/day at standard conditions. What it counts is set by
    /// `gas_rate_basis`.
    pub gas_rate: f64,
    /// Pressure in MPa at the `pressure_boundary` end of the pipe. That is the
    /// fluid inlet only when `pressure_boundary` equals `flow_boundary`; otherwise
    /// it is the fluid outlet and the march runs upstream from it.
    pub inlet_pressure: f64,
    /// Temperature in Kelvin of the fluid entering at `flow_boundary`, whichever
    /// end `inlet_pressure` is given at
    pub inlet_temperature: f64,
    /// Pipe length in meters
    pub length: f64,
    /// Oil rate in Sm3/day
    pub oil_rate: f64,
    /// Absolute pipe roughness in meters
    pub roughness: f64,
    /// Water rate in Sm3/day
    pub water_rate: f64,
    /// Dissolved gas-oil ratio in Sm3/Sm3 (default: 90). Not with `fluid`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dissolved_gas_ratio: Option<f64>,
    /// End of the pipe where the fluid enters (default: "top")
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flow_boundary: Option<PipeEnd>,
    /// Multiphase flow correlation (default: "Beggs-Brill")
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flow_correlation: Option<FlowCorrelationName>,
    /// Black-oil fluid in place of `gas_mw`, `oil_density`, `dissolved_gas_ratio`
    /// and `water_salinity`, as `compare_pipeline_correlations.fluid`:
    /// `fluid_type`, `reference_oil_density` (kg/m3), `dissolved_gas_ratio`
    /// (Sm3/Sm3), `reference_gas_mw` (g/mol), `saturation_pressure_correlation` and
    /// `oil_viscosity_correlation` are required; `salinity` (ppm),
    /// `solution_gas_mw` (g/mol) and the other correlation selectors are optional.
    /// Without it the fluid takes the default correlations (standing, beggs), so
    /// pass a model's fluid here to march with the correlations it names.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fluid: Option<serde_json::Value>,
    /// Gas molecular weight in g/mol (default: 20.279). Not with `fluid`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gas_mw: Option<f64>,
    /// What `gas_rate` counts. "produced": all the gas produced with the oil, as a
    /// test separator measures it; the oil then carries gas_rate ÷ oil_rate in
    /// solution in place of the dissolved gas ratio given. "free" (default): only
    /// the gas beyond oil_rate × the dissolved gas ratio, which the oil carries on
    /// top of it; passing produced gas on this basis counts the solution gas twice.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gas_rate_basis: Option<GasRateBasis>,
    /// Overall heat transfer coefficient in W/(m².K), referred to the pipe inner
    /// surface (default: 5)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub heat_transfer_coefficient: Option<f64>,
    /// Gas in the stream that was not produced with the oil, such as lift gas, in
    /// Sm3/day (default: 0). It flows as gas on either basis.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub injected_gas_rate: Option<f64>,
    /// Stock-tank oil density in kg/m3 (default: 850). Not with `fluid`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oil_density: Option<f64>,
    /// End of the pipe where `inlet_pressure` is given (default: "top")
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pressure_boundary: Option<PipeEnd>,
    /// Surrounding/ambient temperature in Kelvin, for heat transfer (default:
    /// `inlet_temperature`, which makes the pipe isothermal)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub surrounding_temperature: Option<f64>,
    /// Water salinity in ppm (default: 0). Not with `fluid`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub water_salinity: Option<f64>,
}

/// Arguments for [`GraphSolve::calculate_pipeline_traverse`](crate::GraphSolve::calculate_pipeline_traverse).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CalculatePipelineTraverseParams {
    /// Black-oil fluid entering the pipe, as `compare_pipeline_correlations.fluid`:
    /// `fluid_type`, `reference_oil_density` (kg/m3), `dissolved_gas_ratio`
    /// (Sm3/Sm3), `reference_gas_mw` (g/mol), `saturation_pressure_correlation` and
    /// `oil_viscosity_correlation` are required; `salinity` (ppm),
    /// `solution_gas_mw` (g/mol) and the other correlation selectors are optional.
    /// With oil flowing, its `dissolved_gas_ratio` is replaced by the gas-oil ratio
    /// of the rates.
    pub fluid: serde_json::Value,
    /// Rates entering the pipe at standard conditions \[kSm³/day\], as \[gas, oil,
    /// water\]. The gas rate is all the gas produced with the oil, as a test
    /// separator or a solved network's `results.mass_flow.gas_phase_rate` gives it.
    /// The oil carries gas ÷ oil in solution, in place of
    /// `fluid.dissolved_gas_ratio`, and releases it as the pressure falls; with no
    /// oil the gas flows as gas. Lift gas is not part of it: give gas already in
    /// the stream at the inlet in `injected_gas_rate_ksm3_day` and gas that joins
    /// inside the pipe in `injection_points`.
    pub phase_rates_ksm3_day: Vec<f64>,
    /// Pipe geometry segments, as `compare_pipeline_correlations.pipe_segments` and
    /// `pipe_data.pipe_geometry` in a network model. "top" is the end of the first
    /// listed segment and "bottom" the end of the last; for a well list from the
    /// wellhead down. Each segment takes `segment_type` ("pipe" or "restriction"),
    /// `pipe_diameter` (m), `pipe_roughness` (m, absolute),
    /// `surrounding_temperature` (K), `heat_transfer_coefficient` (W/(m²·K)), an
    /// optional `thermal` block, an optional `annulus_inner_diameter` (m), and its
    /// geometry as one of: `pipe_length` (m) with `pipe_angle` (degrees from
    /// vertical going from the bottom end to the top end: 0 when the top end is
    /// straight above, 90 horizontal, 180 when it is straight below);
    /// `measured_depth` and `true_vertical_depth` (m) survey stations; or `end_x`,
    /// `end_y`, `end_z` (m, z up) end points. A segment's `surrounding_temperature`
    /// holds at its end nearer the fluid outlet and runs linearly to the next
    /// segment's.
    pub pipe_segments: serde_json::Value,
    /// Pressure \[MPa\] at `pressure_boundary`.
    pub pressure_mpa: f64,
    /// Fluid temperature \[K\] at `temperature_boundary`.
    pub temperature_k: f64,
    /// End of the pipe where the fluid enters (default: "bottom", the last listed
    /// segment, as on a network pipe flowing from its source to its target).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flow_boundary: Option<PipeEnd>,
    /// Multiphase flow correlation (default: "Beggs-Brill")
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flow_correlation: Option<FlowCorrelationName>,
    /// Gas in the stream at the inlet that was not produced with the oil, such as
    /// lift gas that joined upstream \[kSm³/day\] (default: 0). It flows as gas and
    /// takes the fluid's gas molecular weight. From a solved network it is
    /// `results.mass_flow.free_gas_phase_rate`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub injected_gas_rate_ksm3_day: Option<f64>,
    /// Gas that joins the stream inside the pipe, such as lift gas at a gas-lift
    /// valve. Downstream of each point the stream carries the added gas, and its
    /// gas takes the blended molecular weight.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub injection_points: Option<Vec<serde_json::Value>>,
    /// End of the pipe where `pressure_mpa` is given (default: the `flow_boundary`
    /// end). For a well flowing to a known wellhead pressure it is "top", with
    /// `flow_boundary` "bottom".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pressure_boundary: Option<PipeEnd>,
    /// Measured depth \[m\] at the top end of the pipe, which MD/TVD stations and
    /// `injection_points` are measured from (default: 0).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference_measured_depth: Option<f64>,
    /// True vertical depth \[m\] at `reference_measured_depth` (default: 0).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference_true_vertical_depth: Option<f64>,
    /// X coordinate \[m\] the first `end_x`/`end_y`/`end_z` segment starts from
    /// (default: 0).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference_x: Option<f64>,
    /// Y coordinate \[m\] of that start point (default: 0).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference_y: Option<f64>,
    /// Z coordinate \[m, up\] of that start point (default: 0).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference_z: Option<f64>,
    /// End of the pipe where `temperature_k` is given (default: the `flow_boundary`
    /// end, the entering fluid's temperature). At the other end it is the
    /// temperature the fluid leaves at, and the entering temperature is solved for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature_boundary: Option<PipeEnd>,
}

/// Arguments for [`GraphSolve::calculate_pressure_drop`](crate::GraphSolve::calculate_pressure_drop).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CalculatePressureDropParams {
    /// Pipe angle from vertical in degrees, in the flow direction (0=vertical
    /// upflow, 90=horizontal, 180=vertical downflow)
    pub angle: f64,
    /// Multiphase flow correlation (e.g. "Beggs-Brill", "Griffith-Wallis", "KISS").
    pub correlation: FlowCorrelationName,
    /// Densities \[gas, oil, water\] in kg/m3
    pub density: Vec<f64>,
    /// Pipe diameter in meters
    pub diameter: f64,
    /// Gas-liquid interfacial tension in N/m
    pub ift: f64,
    /// Pressure in MPa
    pub pressure: f64,
    /// Absolute pipe roughness in meters
    pub roughness: f64,
    /// Superficial velocities \[gas, oil, water\] in m/s
    pub velocity: Vec<f64>,
    /// Viscosities \[gas, oil, water\] in Pa.s
    pub viscosity: Vec<f64>,
}

/// Arguments for [`GraphSolve::calculate_pump`](crate::GraphSolve::calculate_pump).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CalculatePumpParams {
    /// Suction pressure in MPa.
    pub inlet_pressure: f64,
    /// Suction temperature in Kelvin.
    pub inlet_temperature: f64,
    /// Multistage centrifugal pump on stage curves. Replaces `head_curve`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub centrifugal: Option<serde_json::Value>,
    /// Compositional stream in place of `fluid`: components, mole fractions and a
    /// cubic equation of state, with `mass_rate` (kg/s). Each march step flashes
    /// the stream at its own pressure and temperature.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub composition: Option<serde_json::Value>,
    /// The drive turning a `centrifugal` pump, as a network drive node's
    /// `drive_data` without `driven`: motor, variable-speed drive, transformer,
    /// cable and cooling. Its `setting` defaults to the block's `speed`, its
    /// motor's `rated_speed` to the first section's `reference_speed`. With it the
    /// result carries the drive's frequency, load, current, voltages, losses and
    /// surface power.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drive: Option<serde_json::Value>,
    /// Hydraulic efficiency (0-1) of a head-curve pump, and of any section without
    /// a stage-curve efficiency. Needed only then.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub efficiency: Option<f64>,
    /// The pumped stream: standard-condition rates and black-oil PVT. It is
    /// evaluated at the inlet of every march step, so free gas compresses and
    /// redissolves along the pump. Give this or `composition`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fluid: Option<serde_json::Value>,
    /// Single head curve as \[flow m3/s in situ, head m\] pairs, flow strictly
    /// increasing. Needed unless `centrifugal` is given, which replaces it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub head_curve: Option<Vec<Vec<f64>>>,
    /// Mechanical efficiency (0-1, default: 0.95). Shaft power = hydraulic power /
    /// (hydraulic efficiency × mechanical efficiency).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mechanical_efficiency: Option<f64>,
    /// Minor loss coefficient on the nozzle velocity head (default: 0). Applied
    /// only with `nozzle_diameter`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minor_loss_coefficient: Option<f64>,
    /// Pump nozzle bore in m, the reference area for `minor_loss_coefficient`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nozzle_diameter: Option<f64>,
    /// Net positive suction head required in m, at the first section's reference
    /// speed; it scales with speed squared (default: 0, no check).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub npsh_required: Option<f64>,
    /// Fixed pressure rise in MPa, in place of curves: the pump delivers it
    /// whatever the flow, the scalar `efficiency` (0.6 when omitted) gives the
    /// shaft power and heat, and a `centrifugal` block and `drive` beside it give
    /// `implied_speed_rpm` and the motor figures.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pressure_rise: Option<f64>,
}

/// Arguments for [`GraphSolve::calculate_pump_head`](crate::GraphSolve::calculate_pump_head).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CalculatePumpHeadParams {
    /// Flow rate in m3/day
    pub flow_rate: f64,
    /// Head curve as array of \[rate_m3_day, head_m\] pairs (flow in m3/day, unlike
    /// the network pump's m3/s)
    pub head_curve: Vec<Vec<f64>>,
    /// Inlet pressure in MPa
    pub inlet_pressure: f64,
    /// Inlet temperature in Kelvin (passed through to the outlet)
    pub inlet_temperature: f64,
    /// Liquid density in kg/m3
    pub liquid_density: f64,
}

/// Arguments for [`GraphSolve::calculate_rate_from_choke`](crate::GraphSolve::calculate_rate_from_choke).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CalculateRateFromChokeParams {
    /// Choke diameter in meters
    pub choke_diameter: f64,
    /// Target downstream pressure in MPa (must be < upstream_pressure)
    pub downstream_pressure: f64,
    /// Inlet pressure in MPa
    pub upstream_pressure: f64,
    /// Inlet temperature in Kelvin
    pub upstream_temperature: f64,
    /// Fix condensate-to-gas ratio (oil / free_gas) in Sm3/Sm3
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cgr: Option<f64>,
    /// Choke discharge coefficient Cd, in (0, 1\] (default: 0.68441971). The mass
    /// rate at a given pressure ratio is proportional to Cd.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discharge_coefficient: Option<f64>,
    /// Dissolved GOR in Sm3/Sm3 (default: 90)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dissolved_gor: Option<f64>,
    /// Phase held fixed while others scale to match pressure drop. One of:
    /// "free_gas" (default), "oil", "water", "all".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fixed: Option<String>,
    /// Seed free gas rate in Sm3/day (optional; default 0)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub free_gas_rate: Option<f64>,
    /// Gas molecular weight in g/mol (default: 20.279)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gas_mw: Option<f64>,
    /// Fix free-gas-to-oil ratio in Sm3/Sm3 (gor = free_gas / oil)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gor: Option<f64>,
    /// Stock-tank oil density in kg/m3 (default: 850)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oil_density: Option<f64>,
    /// Seed oil rate in Sm3/day (optional; default 0)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oil_rate: Option<f64>,
    /// Exponent m of the pressure recovery downstream of the vena contracta, p_out
    /// = p_in - (p_in - p_vc)(1 - (d/D)^m) with p_vc the vena-contracta pressure;
    /// positive (default: 2.99996817)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub perry_multiplier: Option<f64>,
    /// Upstream pipe inner diameter divided by the choke diameter, D/d, greater
    /// than 1 (default: 5.46554744). Sets how much of the pressure drop to the vena
    /// contracta is recovered downstream.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pipe_diameter_ratio: Option<f64>,
    /// Slip model (default: hydro)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slip_model: Option<SlipModelName>,
    /// Optional target downstream temperature in K — reported as a match check
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_downstream_temperature: Option<f64>,
    /// Seed water rate in Sm3/day (optional; default 0)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub water_rate: Option<f64>,
    /// Water salinity in ppm (default: 0)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub water_salinity: Option<f64>,
    /// Fix watercut = water / (oil + water), in PERCENT \[0, 100\] — the same
    /// convention as `source_sink_data.water_cut` (10 means 10 %)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub watercut: Option<f64>,
    /// Fix water-to-gas ratio in Sm3/Sm3
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wgr: Option<f64>,
}

/// Arguments for [`GraphSolve::calculate_reciprocating_compressor`](crate::GraphSolve::calculate_reciprocating_compressor).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CalculateReciprocatingCompressorParams {
    /// Discharge (flange) pressure in MPa. Must be greater than inlet_pressure.
    pub discharge_pressure: f64,
    /// Suction (inlet) pressure in MPa.
    pub inlet_pressure: f64,
    /// Suction (inlet) temperature in Kelvin.
    pub inlet_temperature: f64,
    /// Running speed in rpm (must be > 0).
    pub speed_rpm: f64,
    /// Swept (displacement) volume per revolution in m^3 (must be > 0).
    pub swept_volume_per_rev_m3: f64,
    /// Clearance volume as a fraction of swept volume (default: 0.12).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub clearance_fraction: Option<f64>,
    /// CO2 mole fraction in the gas (default: 0).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub co2_fraction: Option<f64>,
    /// Compositional gas in place of the GERG gas (`gas_molecular_weight` and
    /// impurity fractions): components, mole fractions and cubic equation of state.
    /// `mass_rate` is not used; the machine sets the flow.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub composition: Option<serde_json::Value>,
    /// Gas molecular weight in g/mol (default: 20.279).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gas_molecular_weight: Option<f64>,
    /// H2S mole fraction in the gas (default: 0).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub h2s_fraction: Option<f64>,
    /// Upper guard on the per-stage pressure ratio the solver may explore (default:
    /// 6.0).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_pressure_ratio: Option<f64>,
    /// Mechanical efficiency (0-1, default: 0.95); converts fluid power to shaft
    /// power.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mechanical_efficiency: Option<f64>,
    /// Path method (default huntington_3point): ideal_gas_exact, schultz
    /// (compressor only), sandberg_colby_endpoint, huntington_2point,
    /// huntington_3point, huntington_4point, reference_2017, reference_1985,
    /// hundseid_small_stage, improved_hundseid, sandberg_colby_multistep,
    /// taher_evans_cubic, sandberg_colby_huntington_weyermann.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
    /// Lower guard on the per-stage pressure ratio (default: 1.0).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_pressure_ratio: Option<f64>,
    /// N2 mole fraction in the gas (default: 0).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub n2_fraction: Option<f64>,
    /// Polytropic efficiency (0-1, default: 0.80). Native turbo parameter; the
    /// result also reports the back-computed isentropic efficiency.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub polytropic_efficiency: Option<f64>,
}

/// Arguments for [`GraphSolve::calculate_reid_vapour_pressure`](crate::GraphSolve::calculate_reid_vapour_pressure).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CalculateReidVapourPressureParams {
    /// Liquid mole fractions, one per component, summing to 1
    pub liquid_mole_fractions: Vec<f64>,
    /// Binary interaction coefficient overrides; each replaces the value of its
    /// pair and the other pairs keep the database or correlation value
    #[serde(skip_serializing_if = "Option::is_none")]
    pub binary_interactions: Option<Vec<serde_json::Value>>,
    /// Component names: built-in database names in any case (see
    /// list_eos_components) or the short codes C1, C2, C3, iC4, nC4, iC5, nC5, N2,
    /// CO2, H2S, H2O, O2, H2, Ar. An unknown name is an error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub component_names: Option<Vec<String>>,
    /// Full component definitions (alternative to component_names)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub components: Option<Vec<serde_json::Value>>,
    /// Cubic equation of state (default PengRobinson)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eos_model: Option<EosModelName>,
}

/// Arguments for [`GraphSolve::calculate_saturation_pressure`](crate::GraphSolve::calculate_saturation_pressure).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CalculateSaturationPressureParams {
    /// Feed mole fractions, one per component, summing to 1
    pub mole_fractions: Vec<f64>,
    /// Saturation algorithm (default classical)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub algorithm: Option<SaturationAlgorithmName>,
    /// Binary interaction coefficient overrides; each replaces the value of its
    /// pair and the other pairs keep the database or correlation value
    #[serde(skip_serializing_if = "Option::is_none")]
    pub binary_interactions: Option<Vec<serde_json::Value>>,
    /// Saturation boundary (default bubble)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub boundary: Option<SaturationBoundaryName>,
    /// Component names: built-in database names in any case (see
    /// list_eos_components) or the short codes C1, C2, C3, iC4, nC4, iC5, nC5, N2,
    /// CO2, H2S, H2O, O2, H2, Ar. An unknown name is an error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub component_names: Option<Vec<String>>,
    /// Full component definitions (alternative to component_names)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub components: Option<Vec<serde_json::Value>>,
    /// Cubic equation of state (default PengRobinson)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eos_model: Option<EosModelName>,
    /// Pressure in MPa: solve for the saturation temperature. Give this or
    /// temperature_k.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pressure_mpa: Option<f64>,
    /// Temperature in Kelvin: solve for the saturation pressure. Give this or
    /// pressure_mpa.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature_k: Option<f64>,
}

/// Arguments for [`GraphSolve::calculate_screw_compressor`](crate::GraphSolve::calculate_screw_compressor).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CalculateScrewCompressorParams {
    /// Discharge pressure in MPa (must exceed inlet_pressure).
    pub discharge_pressure: f64,
    /// Displacement (swept volume) per revolution in m^3, > 0.
    pub displacement_per_rev_m3: f64,
    /// Suction pressure in MPa.
    pub inlet_pressure: f64,
    /// Suction temperature in Kelvin.
    pub inlet_temperature: f64,
    /// Shaft speed in revolutions per second (50 rev/s = 3000 rpm), > 0. A network
    /// `screw_simple_pd` machine takes its `shaft_speed` in rad/s instead (2π ×
    /// rev/s).
    pub shaft_speed_rev_s: f64,
    /// CO2 mole fraction (default: 0).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub co2_fraction: Option<f64>,
    /// Compositional gas in place of the GERG gas (`gas_molecular_weight` and
    /// impurity fractions): components, mole fractions and cubic equation of state.
    /// `mass_rate` is not used; the machine sets the flow.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub composition: Option<serde_json::Value>,
    /// Gas molecular weight in g/mol (default: 20.279).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gas_molecular_weight: Option<f64>,
    /// H2S mole fraction (default: 0).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub h2s_fraction: Option<f64>,
    /// Mechanical efficiency (0-1, default: 0.95).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mechanical_efficiency: Option<f64>,
    /// Path method (default huntington_3point): ideal_gas_exact, schultz
    /// (compressor only), sandberg_colby_endpoint, huntington_2point,
    /// huntington_3point, huntington_4point, reference_2017, reference_1985,
    /// hundseid_small_stage, improved_hundseid, sandberg_colby_multistep,
    /// taher_evans_cubic, sandberg_colby_huntington_weyermann.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
    /// N2 mole fraction (default: 0).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub n2_fraction: Option<f64>,
    /// Internal polytropic efficiency (0-1, default: 0.70).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub polytropic_efficiency: Option<f64>,
    /// Screw subtype: "dry" (default), "oil_flooded", or "water_injected".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtype: Option<String>,
    /// Volumetric efficiency (0-1, default: 0.85).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub volumetric_efficiency: Option<f64>,
}

/// Arguments for [`GraphSolve::calculate_trickle_inputs`](crate::GraphSolve::calculate_trickle_inputs).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CalculateTrickleInputsParams {
    /// Pipe inner diameter in meters
    pub diameter: f64,
    /// The fluid: a network `fluids` entry ({id, model_type: black_oil | table |
    /// equation_of_state | correlations, model}), as solve_network and the
    /// transient tools take it, or a bare black-oil model (the fields of
    /// calculate_fluid_properties.fluid_properties)
    pub fluid: serde_json::Value,
    /// Pressure at the point in MPa
    pub pressure: f64,
    /// Temperature at the point in K
    pub temperature: f64,
    /// Pipe angle from vertical in degrees in the flow direction (0=vertical
    /// upflow, 90=horizontal), passed through to the trickle_detail input
    #[serde(skip_serializing_if = "Option::is_none")]
    pub angle: Option<f64>,
    /// Total gas rate in Sm3/day at standard conditions, dissolved and free.
    /// Omitted, the fluid's own GOR times `oil_rate` (a black-oil
    /// `dissolved_gas_ratio`, or the surface GOR of an equation-of-state
    /// composition); a table or correlations fluid needs it
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gas_rate: Option<f64>,
    /// Oil (or condensate) rate in Sm3/day at standard conditions (default 0)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oil_rate: Option<f64>,
    /// Absolute pipe roughness in meters, passed through to the trickle_detail
    /// input
    #[serde(skip_serializing_if = "Option::is_none")]
    pub roughness: Option<f64>,
    /// Water salinity in ppm (default: a black-oil model's `salinity`, else fresh
    /// water; a correlations fluid carries its own)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub salinity: Option<f64>,
    /// Water rate in Sm3/day at standard conditions (default 0)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub water_rate: Option<f64>,
}

/// Arguments for [`GraphSolve::calculate_turbine`](crate::GraphSolve::calculate_turbine).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CalculateTurbineParams {
    /// Inlet pressure in MPa
    pub inlet_pressure: f64,
    /// Inlet temperature in Kelvin
    pub inlet_temperature: f64,
    /// Pressure ratio (outlet/inlet, must be 0 < PR < 1.0)
    pub pressure_ratio: f64,
    /// Compositional stream in place of `fluid`: components, mole fractions, cubic
    /// equation of state and `mass_rate` (kg/s), which sets the flow.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub composition: Option<serde_json::Value>,
    /// Black-oil fluid: `gas_rate` (Sm3/day) sets the mass flow and `gas_mw` the
    /// dry GERG-2008 gas. Give this or `composition`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fluid: Option<serde_json::Value>,
    /// Isentropic efficiency (0–1), in place of `polytropic_efficiency`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub isentropic_efficiency: Option<f64>,
    /// Mechanical efficiency (0–1, default: 0.95)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mechanical_efficiency: Option<f64>,
    /// Path method (default huntington_3point): ideal_gas_exact, schultz
    /// (compressor only), sandberg_colby_endpoint, huntington_2point,
    /// huntington_3point, huntington_4point, reference_2017, reference_1985,
    /// hundseid_small_stage, improved_hundseid, sandberg_colby_multistep,
    /// taher_evans_cubic, sandberg_colby_huntington_weyermann.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
    /// Polytropic efficiency (0–1, default: 0.80). Native parameter of the turbo
    /// centrifugal expander model. The result reports both the polytropic and the
    /// back-computed isentropic efficiency.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub polytropic_efficiency: Option<f64>,
}

/// Arguments for [`GraphSolve::calculate_turbo_machine`](crate::GraphSolve::calculate_turbo_machine).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CalculateTurboMachineParams {
    /// Inlet (suction) pressure in MPa
    pub inlet_pressure: f64,
    /// Inlet (suction) temperature in Kelvin
    pub inlet_temperature: f64,
    /// The machine, tagged by `kind`, exactly as on a network compressor or turbine
    /// edge. Every kind takes an optional path `method` (default
    /// huntington_3point).
    pub turbo_machine: serde_json::Value,
    /// Compositional stream: components, mole fractions, equation of state and
    /// `mass_rate` (kg/s). Give this or `fluid`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub composition: Option<serde_json::Value>,
    /// Discharge pressure in MPa, for a positive-displacement machine solved for
    /// its capacity. Give this or a flow, not both.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discharge_pressure: Option<f64>,
    /// Black-oil fluid: `gas_rate` (Sm3/day) sets the mass flow and `gas_mw` the
    /// GERG-2008 gas. Give this or `composition`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fluid: Option<serde_json::Value>,
    /// Mechanical efficiency (0–1, default 0.95), for machines whose result carries
    /// no shaft power of its own.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mechanical_efficiency: Option<f64>,
    /// Compressor (default) or expander.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<TurboModeName>,
}

/// Arguments for [`GraphSolve::calculate_volumetrics`](crate::GraphSolve::calculate_volumetrics).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CalculateVolumetricsParams {
    /// Volumetrics request as a JSON string: `{ "area_m2": ..., "thickness_m": ...,
    /// "net_to_gross"?: ..., "porosity": ..., "water_saturation": ..., "oil_fvf"?:
    /// ..., "gas_fvf"?: ... }`. Each field is a scalar or a per-realisation array
    /// (scalars broadcast).
    pub volumetrics_json: serde_json::Value,
}

/// Arguments for [`GraphSolve::calculate_water_properties`](crate::GraphSolve::calculate_water_properties).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CalculateWaterPropertiesParams {
    /// Pressure in MPa (valid range: 0.1 to 150)
    pub pressure: f64,
    /// Temperature in Kelvin (valid range: 273.15 to 500, the correlation range)
    pub temperature: f64,
    /// Density and compressibility correlation: "internal" (default, Batzle-Wang),
    /// "batzle_wang", "mao_duan" or "spivey_mccain_north"
    #[serde(skip_serializing_if = "Option::is_none")]
    pub density_correlation: Option<String>,
    /// Water salinity in ppm (default: 0)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub salinity: Option<f64>,
    /// Viscosity correlation: "internal" (default, Mao-Duan), "mao_duan",
    /// "batzle_wang" (no pressure dependence) or "kestin"
    #[serde(skip_serializing_if = "Option::is_none")]
    pub viscosity_correlation: Option<String>,
}

/// Arguments for [`GraphSolve::calculate_wax_deposition_rate`](crate::GraphSolve::calculate_wax_deposition_rate).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CalculateWaxDepositionRateParams {
    /// Ambient (outside-wall) temperature in K
    pub ambient_temperature: f64,
    /// Bulk fluid temperature in K
    pub bulk_temperature: f64,
    /// Overall heat-transfer coefficient \[W/m2/K\]
    pub heat_transfer_coefficient: f64,
    /// Oil density \[kg/m3\]
    pub oil_density: f64,
    /// Wax solubility gradient dWs/dT \[1/K\]: the slope of dissolved wax mass
    /// fraction against temperature. screen_wax_risk returns it for model sle.
    pub solubility_gradient_per_k: f64,
    /// Oil molecular weight \[g/mol\] — for the Wilke-Chang diffusivity estimate
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oil_molecular_weight: Option<f64>,
    /// Oil thermal conductivity \[W/m/K\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oil_thermal_conductivity: Option<f64>,
    /// Oil viscosity \[Pa.s\] — for the Wilke-Chang diffusivity estimate
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oil_viscosity: Option<f64>,
    /// Wax diffusivity \[m2/s\]. Estimated by Wilke-Chang when omitted and the oil
    /// properties below are given.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wax_diffusivity: Option<f64>,
    /// Wax molecular weight \[g/mol\] — for the Wilke-Chang diffusivity estimate
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wax_molecular_weight: Option<f64>,
}

/// Arguments for [`GraphSolve::characterize_pseudo_component`](crate::GraphSolve::characterize_pseudo_component).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CharacterizePseudoComponentParams {
    /// Normal boiling point in Kelvin.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub boiling_point: Option<f64>,
    /// Critical-property correlation (default kesler_lee)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub method: Option<PseudoCriticalMethodName>,
    /// Molecular weight in g/mol.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub molecular_weight: Option<f64>,
    /// Specific gravity (water = 1).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub specific_gravity: Option<f64>,
}

/// Arguments for [`GraphSolve::compare_pipeline_correlations`](crate::GraphSolve::compare_pipeline_correlations).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ComparePipelineCorrelationsParams {
    /// Black-oil fluid, the fields of `calculate_fluid_properties.fluid_properties`
    /// without their defaults: `fluid_type`, `reference_oil_density` (kg/m3),
    /// `dissolved_gas_ratio` (Sm3/Sm3), `reference_gas_mw` (g/mol),
    /// `saturation_pressure_correlation` and `oil_viscosity_correlation` are
    /// required; `salinity` (ppm) and the other correlation selectors are optional.
    /// The gas, oil and water phases are all built from it.
    pub fluid: serde_json::Value,
    /// Inlet boundary state at the upstream end of the pipe.
    pub inlet: serde_json::Value,
    /// Pipe geometry segments, the same shape as `pipe_data.pipe_geometry` in a
    /// network model, listed from the outlet end to the inlet end: the fluid enters
    /// at the last listed segment, as it does on a network pipe flowing from its
    /// source to its target. Each segment takes `segment_type` ("pipe" or
    /// "restriction"), `pipe_diameter` (m), `pipe_roughness` (m, absolute),
    /// `surrounding_temperature` (K), `heat_transfer_coefficient` (W/(m²·K)), an
    /// optional `thermal` block that replaces the scalar coefficient with one
    /// computed from wall, insulation and burial layers, an optional
    /// `annulus_inner_diameter` (m, the tubing outer diameter; `pipe_diameter` is
    /// then the casing inner diameter), and its geometry as one of: `pipe_length`
    /// (m) with `pipe_angle` (degrees from vertical in the flow direction: 0
    /// upflow, 90 horizontal, 180 downflow); `measured_depth` and
    /// `true_vertical_depth` (m) survey stations, sorted by measured depth so the
    /// deepest station is the inlet; or `end_x`, `end_y`, `end_z` (m, z up) end
    /// points, each segment running from the previous end point (the reference
    /// point for the first), with its angle taken in that direction. A
    /// `geometry_mode` on any segment picks the family for the whole pipe ("mdtvd",
    /// "xyz", any other value for length and angle); without one, the first
    /// segment's fields decide. Fields of the other families are ignored.
    pub pipe_segments: serde_json::Value,
    /// Optional subset of correlations to compare. Default: every correlation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub correlations: Option<Vec<FlowCorrelationName>>,
    /// Measured depth \[m\] the first survey station is measured from, as
    /// `pipe_data.reference_measured_depth` (default: 0).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference_measured_depth: Option<f64>,
    /// True vertical depth \[m\] at `reference_measured_depth`, as
    /// `pipe_data.reference_true_vertical_depth` (default: 0).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference_true_vertical_depth: Option<f64>,
    /// X coordinate \[m\] the first `end_x`/`end_y`/`end_z` segment starts from, as
    /// `pipe_data.reference_x` (default: 0).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference_x: Option<f64>,
    /// Y coordinate \[m\] of that start point (default: 0).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference_y: Option<f64>,
    /// Z coordinate \[m, up\] of that start point (default: 0).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference_z: Option<f64>,
}

/// Arguments for [`GraphSolve::compare_pressure_drop_correlations`](crate::GraphSolve::compare_pressure_drop_correlations).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ComparePressureDropCorrelationsParams {
    /// Pipe angle from vertical in degrees, in the flow direction (0=vertical
    /// upflow, 90=horizontal, 180=vertical downflow)
    pub angle: f64,
    /// Densities \[gas, oil, water\] in kg/m3
    pub density: Vec<f64>,
    /// Pipe diameter in meters
    pub diameter: f64,
    /// Gas-liquid interfacial tension in N/m
    pub ift: f64,
    /// Pressure in MPa
    pub pressure: f64,
    /// Absolute pipe roughness in meters
    pub roughness: f64,
    /// Superficial velocities \[gas, oil, water\] in m/s
    pub velocity: Vec<f64>,
    /// Viscosities \[gas, oil, water\] in Pa.s
    pub viscosity: Vec<f64>,
    /// Optional subset of correlations. Default: every correlation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub correlations: Option<Vec<FlowCorrelationName>>,
}

/// Arguments for [`GraphSolve::compute_statistics`](crate::GraphSolve::compute_statistics).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ComputeStatisticsParams {
    /// Statistics request as a JSON string: `{ "outputs": \[{ "label": ...,
    /// "values": \[...\] }, ...\], "inputs": \[...\], "options": { "percentiles":
    /// \[10,50,90\], "n_bins": 20, "sensitivity": "correlation",
    /// "reserves_convention": false } }`.
    pub statistics_json: serde_json::Value,
}

/// Arguments for [`GraphSolve::convert_to_black_oil`](crate::GraphSolve::convert_to_black_oil).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ConvertToBlackOilParams {
    /// Conversion configuration as a JSON object (or string): `{ "composition":
    /// ..., "input": ... }`. The composition is as for the PVT experiment tools.
    /// `input`: `temperature_k` (reservoir, K) and `overall_composition` (mole
    /// fractions) are required. Optional: `reservoir_pressure_mpa` (MPa; the top of
    /// the liberation when above the bubble point), `separator_stages` (each
    /// `temperature_k`, `pressure_mpa`; default the composition's stages) and
    /// `match_options` (`match_pvt` config fields: the correlation names,
    /// `oil_compressibility_treatment`, `watson_characterisation_factor`).
    /// `gas_specific_gravity`, `stock_tank_oil_api` and `gas_to_oil_ratio_scf_stb`
    /// come from the separator test and are refused in `match_options`, as is an
    /// unknown field.
    pub experiment_json: serde_json::Value,
}

/// Arguments for [`GraphSolve::convert_units`](crate::GraphSolve::convert_units).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ConvertUnitsParams {
    /// Source unit (e.g. "psi", "bar", "MPa", "bbl/d", "degF", "mD")
    pub from_unit: String,
    /// Target unit (e.g. "Pa", "MPa", "Sm3/d", "K", "m2")
    pub to_unit: String,
    /// Numeric value to convert
    pub value: f64,
}

/// Arguments for [`GraphSolve::evaluate_flow_assurance_profile`](crate::GraphSolve::evaluate_flow_assurance_profile).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct EvaluateFlowAssuranceProfileParams {
    /// Inlet pressure \[MPa\] from the converged solve
    pub inlet_pressure: f64,
    /// Inlet temperature \[K\]
    pub inlet_temperature: f64,
    /// Total mass flow \[kg/s\]
    pub mass_flow: f64,
    /// Outlet pressure \[MPa\]
    pub outlet_pressure: f64,
    /// Outlet temperature \[K\]
    pub outlet_temperature: f64,
    /// Pipe geometry, inlet to outlet
    pub segments: Vec<serde_json::Value>,
    /// API RP 14E C-factor for the erosion pass (default 100), in the standard's
    /// customary units (ft/s)(lb/ft3)^0.5. By service class: 100 continuous service
    /// in carbon steel, 125 intermittent service, 150 solids-free inhibited or
    /// corrosion-resistant-alloy service; 30 to 50 for sand-bearing production.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub c_factor: Option<f64>,
    /// Component names, for the hydrate and corrosion passes
    #[serde(skip_serializing_if = "Option::is_none")]
    pub component_names: Option<Vec<String>>,
    /// Mixture heat capacity \[J/kg/K\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub heat_capacity: Option<f64>,
    /// Hydrate inhibitor depression already applied to the line \[K\]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inhibitor_depression_k: Option<f64>,
    /// Inlet mixture density \[kg/m3\], for the erosion pass
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inlet_mixture_density: Option<f64>,
    /// Inlet vapour mole fractions, aligned with component_names
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vapor_mole_fractions: Option<Vec<f64>>,
}

/// Arguments for [`GraphSolve::fit_decline`](crate::GraphSolve::fit_decline).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct FitDeclineParams {
    /// Fit request: `{kind?, time, rate, reject_outliers (default true)}`. `kind`
    /// is one of the `generate_decline` models; omit it to fit them all and rank by
    /// R². The fitted `params` use the same names as `generate_decline` (for
    /// `arps`: `initial_rate`, `initial_decline_rate`, `hyperbolic_exponent`).
    pub fit_json: serde_json::Value,
}

/// Arguments for [`GraphSolve::flash_to_surface`](crate::GraphSolve::flash_to_surface).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct FlashToSurfaceParams {
    /// Feed mole fractions, one per component, summing to 1
    pub mole_fractions: Vec<f64>,
    /// Binary interaction coefficient overrides; each replaces the value of its
    /// pair and the other pairs keep the database or correlation value
    #[serde(skip_serializing_if = "Option::is_none")]
    pub binary_interactions: Option<Vec<serde_json::Value>>,
    /// Component names: built-in database names in any case (see
    /// list_eos_components) or the short codes C1, C2, C3, iC4, nC4, iC5, nC5, N2,
    /// CO2, H2S, H2O, O2, H2, Ar. An unknown name is an error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub component_names: Option<Vec<String>>,
    /// Full component definitions (alternative to component_names)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub components: Option<Vec<serde_json::Value>>,
    /// Cubic equation of state (default PengRobinson)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eos_model: Option<EosModelName>,
    /// Separator stage pressures in MPa, one per temperature (default: one stage at
    /// 0.101325 MPa). End at standard conditions for stock-tank values.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub separator_pressures_mpa: Option<Vec<f64>>,
    /// Separator stage temperatures in K, first stage first (default: one stage at
    /// 288.71 K). Give with separator_pressures_mpa.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub separator_temperatures_k: Option<Vec<f64>>,
}

/// Arguments for [`GraphSolve::forecast_material_balance`](crate::GraphSolve::forecast_material_balance).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ForecastMaterialBalanceParams {
    /// The reservoir-system definition of `run_material_balance`
    /// (`production_zones`, `connections`, `production_history`) with a `forecast`
    /// list, one entry per zone to forecast: `{production_zone_id, points,
    /// phase_split?, production_start_date?}`.  - `points`: the forecast's dates in
    /// time order, after the last date   of the zone's history and of the histories
    /// of the zones connected   to it. Each is `{production_date, ...}` with either
    /// `reservoir_pressure` \[MPa\], the tank pressure at the date, from   which
    /// the production follows; or one or more of `oil_rate`,   `gas_rate` and
    /// `water_rate` \[Sm³/day\], averages over the interval   that ends at the
    /// date, from which the pressure follows. A zone may   mix the two from one
    /// date to the next. Optional   `water_injection_rate` and `gas_injection_rate`
    /// \[Sm³/day\] on   either kind of point. - `phase_split`: how the zone's oil,
    /// gas and water are produced   together. `"fractional_flow"` takes each
    /// reservoir phase in   proportion to its mobility kr/μ at the tank's
    /// saturations, with   the zone's `relative_permeability`,
    /// `residual_oil_saturation` and   `critical_gas_saturation`, so the gas-oil
    /// ratio and water cut move   with the tank. `"history"` keeps the proportions
    /// of the last   interval of the zone's production history. Default
    /// `fractional_flow` for a zone that gives `relative_permeability`   (or has no
    /// production history), `history` otherwise. - `production_start_date`: for a
    /// zone with no production history,   which is then forecast from its initial
    /// state.  With rates, the phases given are produced as given and the others
    /// follow from the split, in proportion to the first of oil, gas and water that
    /// is given. With a pressure, the pressure runs in a straight line from the
    /// date before, and the production is what brings the tank to it; connected
    /// zones are solved together. A pressure the tank is already below with nothing
    /// produced cannot be met: the zone produces nothing there and `warnings` says
    /// so.  The result is `run_material_balance`'s, every zone by date, with the
    /// forecast's dates after the history's and flagged `forecast: true`. A
    /// forecast point adds `producing_gas_oil_ratio` \[Sm³/Sm³\] and `water_cut`
    /// over the interval that ends at it; its `average_*` rates \[Sm³/day\] and
    /// cumulatives are the forecast production.
    pub reservoir_json: serde_json::Value,
}

/// Arguments for [`GraphSolve::generate_decline`](crate::GraphSolve::generate_decline).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct GenerateDeclineParams {
    /// Decline-generation request: `{kind, params, times | t_max, n_points (default
    /// 200), economic_limit?}`. `params` is keyed by name for each `kind` (q rate,
    /// t time): - `arps`: `initial_rate`, `initial_decline_rate`,
    /// `hyperbolic_exponent`; q = qi/(1 + b·Di·t)^(1/b), exponential at   b = 0 and
    /// harmonic at b = 1 (Arps, 1945). - `modified_hyperbolic`: the `arps` names
    /// plus   `minimum_decline_rate`; hyperbolic until the instantaneous decline
    /// falls to it, exponential after. - `duong`: `intercept` (q1), `slope` (a),
    /// `time_exponent` (m);   q = q1·t^(−m)·exp(a/(1 − m)·(t^(1−m) − 1)) (Duong,
    /// 2011). - `stretched_exponential`: `initial_rate`, `characteristic_time` (τ),
    /// `exponent` (n); q = qi·exp(−(t/τ)^n) (Valkó, 2009). -
    /// `power_law_exponential`: `initial_rate`, `initial_loss_ratio` (Di),
    /// `infinite_loss_ratio` (D∞), `exponent` (n); q = qi·exp(−D∞·t −   (Di −
    /// D∞)/n·t^n) (after Ilk et al., 2008).  Rates and times are in any consistent
    /// units, and decline rates are per unit of that time. Returns time, rate and
    /// cumulative arrays.
    pub decline_json: serde_json::Value,
}

/// Arguments for [`GraphSolve::generate_ipr_curve`](crate::GraphSolve::generate_ipr_curve).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct GenerateIprCurveParams {
    /// The inflow model: the same object as a row of a network's `sources` library.
    /// Always `inflow_model_id` (any string) and `ipr_model`. Every model except
    /// `table` also needs `reservoir_pressure` \[MPa\], `reservoir_temperature`
    /// \[K\] and a black-oil `fluid` (`fluid_type`, `reference_oil_density`
    /// \[kg/m³\], `reference_gas_mw` \[g/mol\], `dissolved_gas_ratio` \[Sm³/Sm³\],
    /// `saturation_pressure_correlation`, `oil_viscosity_correlation`, optional
    /// `salinity` \[ppm\]). `watercut` is water/(water+oil) in percent (0-100) on
    /// the oil models; on `forchheimer`, `forchheimer_ab`, `vertical_gas_pss`,
    /// `fractured_vertical_gas_pss` and a transient model with a gas fluid it is
    /// the water-gas ratio \[Sm³/Sm³\]. Those four gas deliverability models read
    /// `fluid.dissolved_gas_ratio` as the condensate-gas ratio \[Sm³/Sm³\]; a
    /// transient model with a gas fluid produces no condensate.  Fields each
    /// `ipr_model` needs (permeability mD, lengths m, areas m²): - `table`:
    /// `ipr_table`, a list of points `{oil_rate, gas_rate,   water_rate
    /// \[kSm³/day\], pressure \[MPa\], temperature \[K\]}`; no fluid. - `pi`:
    /// `reservoir_properties.productivity_index` \[Sm³/day/MPa of   liquid at
    /// standard conditions\], `watercut`. - `darcy`:
    /// `reservoir_properties.permeability`,   `well_properties.{wellbore_radius,
    /// skin}`,   `reservoir_dimensions.{drainage_area, reservoir_thickness_tst,
    /// dietz_shape_factor}`, `watercut`. - `fetkovich`: the `darcy` fields plus
    /// `relative_permeability`, one   Corey entry `{phase, residual_saturation,
    /// permeability_endpoint,   exponent}` for each of oil, water and gas. -
    /// `fetkovich_ab`: `ipr_coefficients.{a \[Sm³/day/MPa\], b   \[Sm³/day/MPa²\]}`
    /// in q = a·(pr − psat) + b·(psat² − pwf²), with the   bubble point psat from
    /// `fluid`. - `forchheimer`: `reservoir_properties.permeability`,
    /// `well_properties.{wellbore_radius, skin, perforation_interval}`,
    /// `reservoir_dimensions.{drainage_area, reservoir_thickness_tst}`,
    /// `relative_permeability` (as for `fetkovich`), `watercut`. -
    /// `forchheimer_ab`: `ipr_coefficients.{a \[MPa²·day/Sm³\], b
    /// \[MPa²·day²/Sm⁶\]}` in pr² − pwf² = a·q + b·q². - `vertical_gas_pss`:
    /// `reservoir_properties.permeability`,   `well_properties.{wellbore_radius,
    /// skin}`,   `reservoir_dimensions.{drainage_area, reservoir_thickness_tst}`;
    /// optional `well_properties.perforation_interval`. -
    /// `fractured_vertical_gas_pss`: the `vertical_gas_pss` fields (skin
    /// optional) plus `fracture_properties.half_length` and either
    /// `fracture_properties.fcd` or `fracture_properties.conductivity`   \[mD·m\].
    /// The transient models all need `transient_timestep` \[hours\] (the time the
    /// IPR is evaluated at), `reservoir_properties.{permeability, porosity,
    /// formation_compressibility \[1/MPa\]}` and
    /// `reservoir_dimensions.reservoir_thickness_tst`; `well_properties.skin`
    /// defaults to 0 except on `horizontal_msf`. Per model: - `radial`:
    /// `well_properties.wellbore_radius`;   `reservoir_dimensions.outer_boundary`
    /// `infinite` (default),   `closed` or `constant_pressure`, the last two with
    /// `reservoir_dimensions.drainage_area`. - `partial_penetration`:
    /// `well_properties.{wellbore_radius,   perforation_interval}` (the perforated
    /// height). - `faulted`: `well_properties.wellbore_radius`,
    /// `reservoir_dimensions.fault_distance`; `fault_config` `single`   (default),
    /// `corner`, `intersecting` (with `fault_angle_deg`) or   `channel` (with
    /// `channel_width`). - `composite_radial`: `well_properties.wellbore_radius`,
    /// `reservoir_properties.{stimulated_permeability, stimulated_radius}`;
    /// optional `stimulated_porosity`, `stimulated_compressibility`. -
    /// `horizontal`: `well_properties.{wellbore_radius,   perforation_interval}`
    /// (the completed lateral length). - `uniform_flux_fracture`,
    /// `infinite_conductivity_fracture`:   `fracture_properties.half_length`. -
    /// `bounded_radial_fractured`: `fracture_properties.half_length`,
    /// `fracture_properties.fcd` (or `conductivity` \[mD·m\] with the
    /// permeability), `reservoir_dimensions.drainage_area`,
    /// `well_properties.wellbore_radius`; optional
    /// `fracture_properties.conductivity_type` `infinite` (default) or   `uniform`,
    /// `reservoir_dimensions.dietz_shape_factor` (default   31.62). -
    /// `bounded_rect_fractured`: `fracture_properties.half_length`,
    /// `reservoir_dimensions.{reservoir_length_x, reservoir_length_y}`;   optional
    /// `fracture_properties.conductivity_type`. - `horizontal_msf`:
    /// `fracture_properties.{half_length, width,   permeability}` and optional
    /// `number_of_fractures` (default 1),
    /// `reservoir_dimensions.reservoir_length_x`,
    /// `well_properties.{perforation_interval (lateral length), skin}` and
    /// `dual_porosity_properties.{dual_porosity_model, storativity_ratio,
    /// dual_porosity_flow_capacity}`, where `dual_porosity_model` is 0
    /// (homogeneous), 1 (pseudo-steady-state interporosity flow) or 2   (transient
    /// interporosity flow); all three fields are required.
    pub inflow_model: serde_json::Value,
    /// Number of (P, Q) points to compute. Each point is a real model evaluation.
    /// Range \[2, 200\], default 30 (the canonical solver resolution).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub n_points: Option<i64>,
}

/// Arguments for [`GraphSolve::generate_phase_envelope`](crate::GraphSolve::generate_phase_envelope).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct GeneratePhaseEnvelopeParams {
    /// Feed mole fractions, one per component, summing to 1
    pub mole_fractions: Vec<f64>,
    /// Binary interaction coefficient overrides; each replaces the value of its
    /// pair and the other pairs keep the database or correlation value
    #[serde(skip_serializing_if = "Option::is_none")]
    pub binary_interactions: Option<Vec<serde_json::Value>>,
    /// Component names: built-in database names in any case (see
    /// list_eos_components) or the short codes C1, C2, C3, iC4, nC4, iC5, nC5, N2,
    /// CO2, H2S, H2O, O2, H2, Ar. An unknown name is an error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub component_names: Option<Vec<String>>,
    /// Full component definitions (alternative to component_names)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub components: Option<Vec<serde_json::Value>>,
    /// Cubic equation of state (default PengRobinson)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eos_model: Option<EosModelName>,
}

/// Arguments for [`GraphSolve::generate_samples`](crate::GraphSolve::generate_samples).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct GenerateSamplesParams {
    /// Sample-generation request as a JSON string: `{ "variables": \[{ "name": ...,
    /// "distribution": { "dist_type": "normal", "mean": ..., "std_dev": ... } },
    /// ...\], "n_samples": N, "method": "latin_hypercube" | "random" | "sobol",
    /// "correlations": \[...\], "seed": 0 }`.
    pub samples_json: serde_json::Value,
}

/// Arguments for [`GraphSolve::generate_type_curve`](crate::GraphSolve::generate_type_curve).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct GenerateTypeCurveParams {
    /// The inflow model, as for `generate_ipr_curve`, with a transient `ipr_model`:
    /// `radial`, `partial_penetration`, `faulted`, `composite_radial`,
    /// `horizontal`, `uniform_flux_fracture`, `infinite_conductivity_fracture`,
    /// `bounded_radial_fractured`, `bounded_rect_fractured` or `horizontal_msf`.
    /// The model is built in full, so it needs every input its IPR does,
    /// `transient_timestep` included (see the per-model list on
    /// `generate_ipr_curve`: outer boundary, fault configuration and distances,
    /// fracture conductivity type, fcd, number of fractures, stimulated radius).
    /// The dimensionless groups are derived from those inputs and returned as
    /// `type_curve_parameters`; there is no input block for them.
    pub inflow_model: serde_json::Value,
    /// Number of log-spaced `tD` points. Range \[2, 200\], default 50.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub n: Option<i64>,
    /// Upper bound of the dimensionless time grid. Default `1e6`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub td_max: Option<f64>,
    /// Lower bound of the dimensionless time grid. Default `1e-2`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub td_min: Option<f64>,
}

/// Arguments for [`GraphSolve::get_eos_component`](crate::GraphSolve::get_eos_component).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct GetEosComponentParams {
    /// Component to look up: a database name in any case or a short code (e.g.
    /// "methane", "C1", "CO2")
    pub name: String,
}

/// Arguments for [`GraphSolve::import_prp_fluid`](crate::GraphSolve::import_prp_fluid).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ImportPrpFluidParams {
    /// The text of a PVTsim `.prp` fluid file (format versions 16 and 19): the
    /// header, the equation type, the component table (mole percent, Tc degF, Pc
    /// psig, acentric factor, MW, SG, Vc l/kmol, volume shift, Tb degF, parachor,
    /// ...), the binary interaction coefficients and the volume shift flag.
    pub prp_text: String,
}

/// Arguments for [`GraphSolve::list_correlations`](crate::GraphSolve::list_correlations).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ListCorrelationsParams {
    /// Optional category filter. One of: "flow", "bubble_point",
    /// "formation_volume_factor", "oil_viscosity", "dead_oil_viscosity",
    /// "saturated_oil_viscosity", "undersaturated_oil_viscosity",
    /// "oil_compressibility", "hydrocarbon_ift", "gas_zfactor", "gas_viscosity",
    /// "gas_critical_properties", "oil_heat_capacity", "choke_slip", "eos", "ipr".
    /// Omit to list all categories.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
}

/// Arguments for [`GraphSolve::list_eos_binary_interactions`](crate::GraphSolve::list_eos_binary_interactions).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ListEosBinaryInteractionsParams {
    /// Component to list binary interaction parameters for: a database name in any
    /// case or a short code (e.g. "methane", "C1", "CO2")
    pub name: String,
}

/// Arguments for [`GraphSolve::match_fetkovich_ab`](crate::GraphSolve::match_fetkovich_ab).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct MatchFetkovichAbParams {
    /// The inflow model (see `generate_ipr_curve` for the fields each `ipr_model`
    /// needs) plus the data the tool consumes: - matching: `test_points`, at least
    /// 2 observed points, each   `{oil_rate, gas_rate, water_rate, pressure,
    /// temperature}` with rates   in kSm³/day at standard conditions, `pressure`
    /// the measured flowing   bottom-hole pressure \[MPa\] and `temperature` \[K\].
    /// All five are   required (0 for an absent phase). The fit reads `oil_rate`
    /// for the   oil models and `gas_rate` for `forchheimer_ab`. The coefficient
    /// being   fitted need not be supplied. - `transient_bhp_history`:
    /// `rate_history`, steps `{time_hours, rate}`   with the rate in kSm³/day of
    /// the fluid's primary phase. - `transient_rate_history`: `pressure_history`,
    /// steps `{time_hours,   pressure \[MPa\]}`. - `rta_diagnostics`:
    /// `rta_history`, samples `{time_hours, rate   \[kSm³/day\], pressure
    /// \[MPa\]}`.  The three history tools need a transient `ipr_model`.
    pub inflow_model: serde_json::Value,
}

/// Arguments for [`GraphSolve::match_forchheimer_ab`](crate::GraphSolve::match_forchheimer_ab).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct MatchForchheimerAbParams {
    /// The inflow model (see `generate_ipr_curve` for the fields each `ipr_model`
    /// needs) plus the data the tool consumes: - matching: `test_points`, at least
    /// 2 observed points, each   `{oil_rate, gas_rate, water_rate, pressure,
    /// temperature}` with rates   in kSm³/day at standard conditions, `pressure`
    /// the measured flowing   bottom-hole pressure \[MPa\] and `temperature` \[K\].
    /// All five are   required (0 for an absent phase). The fit reads `oil_rate`
    /// for the   oil models and `gas_rate` for `forchheimer_ab`. The coefficient
    /// being   fitted need not be supplied. - `transient_bhp_history`:
    /// `rate_history`, steps `{time_hours, rate}`   with the rate in kSm³/day of
    /// the fluid's primary phase. - `transient_rate_history`: `pressure_history`,
    /// steps `{time_hours,   pressure \[MPa\]}`. - `rta_diagnostics`:
    /// `rta_history`, samples `{time_hours, rate   \[kSm³/day\], pressure
    /// \[MPa\]}`.  The three history tools need a transient `ipr_model`.
    pub inflow_model: serde_json::Value,
}

/// Arguments for [`GraphSolve::match_material_balance`](crate::GraphSolve::match_material_balance).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct MatchMaterialBalanceParams {
    /// The reservoir-system definition of `run_material_balance`
    /// (`production_zones`, `connections`, `production_history`) with a `fit` block
    /// beside them. History points carry the measured `reservoir_pressure` \[MPa\]
    /// to match; points without one are balanced but not matched. Connected zones
    /// are matched together.  `fit`: `{parameters, observations?, constraints?,
    /// options?}`. - `parameters`: what may move. Each is a property name alone
    /// (that   property of every zone with a history), or   `{zone | connection:
    /// \[id, id\], property, min?, max?, initial?,   scale?}`, or a multiplier
    /// `{name, multiplies: \[{zone |   connection, property}, ...\], min?, max?}`
    /// that scales several   values together. Zone properties: `stoiip`, `giip`
    /// \[MMSm³\],   `gas_cap_ratio` (gas cap pore volume over oil pore volume; the
    /// better variable than `giip` beside `stoiip`), `pressure`,
    /// `water_saturation`, `formation_compressibility`,   `water_compressibility`,
    /// `residual_oil_saturation`,   `critical_gas_saturation`, `reference_depth`,
    /// `dissolved_gas_ratio`, `reference_oil_density`,   `reference_gas_mw`,
    /// `salinity`, `aquifer.initial_pressure`,   `aquifer.max_influx`,
    /// `aquifer.productivity_index`,   `aquifer.aquifer_constant`,
    /// `aquifer.td_per_time`, and
    /// `relative_permeability.<oil|gas|water>.<exponent|endpoint>`.   Connection
    /// properties: `flow_coefficient`,   `flow_potential_boundary`,
    /// `fluid_phase_fractions.<gas|oil|water>`.   `min` and `max` are the limits
    /// the value stays within; without   them a property takes a default range
    /// (volumes, aquifer constants   and transmissibility three decades either side
    /// of the starting   value). `scale` is `linear` or `log`. The starting value
    /// is the   one the model gives unless `initial` is set. - `observations`:
    /// `{type: "pressure", sigma?, zone?}` sets the   uncertainty of the measured
    /// pressures \[MPa\], default 0.1 (a history   point's own
    /// `reservoir_pressure_sigma` comes first). Further   measurements, each with
    /// `value` and `sigma`: `{type:   "pressure_difference", zones: \[a, b\],
    /// date}` (a less b),   `{type: "saturation", zone, phase, date}`, `{type:
    /// "influx", zone,   date}` (cumulative aquifer influx), `{type: "transfer",
    /// zone,   component, date}` (net oil, gas or water the zone's connections
    /// have brought it). `{type: "prior", zone | connection, property,   value,
    /// sigma}` (or `name` for a multiplier) is an independent   estimate of a
    /// fitted quantity. A `date` is a `production_date` of   the zone's history, or
    /// "last". - `constraints`: `{sum: \[{zone, property}, ...\], min?, max?}`
    /// limits   the sum of properties, fitted or not; `{result: {zone, quantity,
    /// date}, min?, max?}` limits a result, `quantity` one of
    /// `reservoir_pressure`, `so`, `sg`, `sw`, `we`, `net_oil_received`,
    /// `net_gas_received`, `net_water_received`. - `options`: `{solver?, starts?,
    /// hessian?, loss?, huber_limit?,   max_iterations?, tolerance?, threads?}`.
    /// `solver` is   `interior_point` (default) or `levenberg_marquardt`, which
    /// fits   `stoiip`, `giip` and aquifer constants of a model of one zone only
    /// and serves as a check. `starts` searches from several starting   points and
    /// keeps the best. `loss` is `squared` (default) or   `huber`, which holds
    /// outliers.  The earlier form `{parameters: \[names\], bounds: {name:
    /// \[lowest, highest\]}, production_zone_id?, max_iterations?}` is still read.
    pub reservoir_json: serde_json::Value,
}

/// Arguments for [`GraphSolve::match_parameters`](crate::GraphSolve::match_parameters).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct MatchParametersParams {
    /// The inflow model with observed `test_points`, as for the specific matching
    /// tools.
    pub inflow_model: serde_json::Value,
    /// Which coefficient to fit. When omitted it follows `ipr_model`: `pi` fits the
    /// productivity index, `darcy` and `fetkovich` the skin, `forchheimer_ab` and
    /// `fetkovich_ab` their A and B.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub match_target: Option<MatchTargetName>,
}

/// Arguments for [`GraphSolve::match_productivity_index`](crate::GraphSolve::match_productivity_index).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct MatchProductivityIndexParams {
    /// The inflow model (see `generate_ipr_curve` for the fields each `ipr_model`
    /// needs) plus the data the tool consumes: - matching: `test_points`, at least
    /// 2 observed points, each   `{oil_rate, gas_rate, water_rate, pressure,
    /// temperature}` with rates   in kSm³/day at standard conditions, `pressure`
    /// the measured flowing   bottom-hole pressure \[MPa\] and `temperature` \[K\].
    /// All five are   required (0 for an absent phase). The fit reads `oil_rate`
    /// for the   oil models and `gas_rate` for `forchheimer_ab`. The coefficient
    /// being   fitted need not be supplied. - `transient_bhp_history`:
    /// `rate_history`, steps `{time_hours, rate}`   with the rate in kSm³/day of
    /// the fluid's primary phase. - `transient_rate_history`: `pressure_history`,
    /// steps `{time_hours,   pressure \[MPa\]}`. - `rta_diagnostics`:
    /// `rta_history`, samples `{time_hours, rate   \[kSm³/day\], pressure
    /// \[MPa\]}`.  The three history tools need a transient `ipr_model`.
    pub inflow_model: serde_json::Value,
}

/// Arguments for [`GraphSolve::match_pvt`](crate::GraphSolve::match_pvt).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct MatchPvtParams {
    /// PVT-match configuration as a JSON object (or string): `{ "config": ...,
    /// "lab": ... }`. `config` is the fluid, in FIELD UNITS: `gas_specific_gravity`
    /// (air = 1), `stock_tank_oil_api` (degrees API) and `gas_to_oil_ratio_scf_stb`
    /// (scf/STB, not Sm3/Sm3), all required. Optional in `config`: the correlations
    /// to match, by the names of a black-oil fluid
    /// (`saturation_pressure_correlation`, `solution_gas_ratio_correlation`,
    /// `formation_volume_factor_correlation`, `oil_compressibility_correlation`,
    /// `oil_viscosity_correlation`, `dead_oil_viscosity_correlation`,
    /// `saturated_oil_viscosity_correlation`,
    /// `undersaturated_oil_viscosity_correlation`),
    /// `watson_characterisation_factor` and `oil_compressibility_treatment`
    /// (`select`, the default, or `match`). `lab` is SI: `measured_pb_mpa` (MPa),
    /// `temperature_k` (K) and `pressures_mpa` (MPa) are required; `measured_rs`
    /// (Sm3/Sm3), `measured_bo`, `measured_viscosity` (Pa.s) and `measured_density`
    /// (kg/m3) are optional, one value per pressure. Also optional in `lab`:
    /// `pb_at_temperatures`, a list of `{ "temperature_k", "pb_mpa" }` bubble
    /// points at other temperatures. They choose the bubble-point correlation by
    /// its temperature dependence; the multiplier is still set by `measured_pb_mpa`
    /// at `temperature_k`.
    pub match_json: serde_json::Value,
}

/// Arguments for [`GraphSolve::match_skin`](crate::GraphSolve::match_skin).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct MatchSkinParams {
    /// The inflow model (see `generate_ipr_curve` for the fields each `ipr_model`
    /// needs) plus the data the tool consumes: - matching: `test_points`, at least
    /// 2 observed points, each   `{oil_rate, gas_rate, water_rate, pressure,
    /// temperature}` with rates   in kSm³/day at standard conditions, `pressure`
    /// the measured flowing   bottom-hole pressure \[MPa\] and `temperature` \[K\].
    /// All five are   required (0 for an absent phase). The fit reads `oil_rate`
    /// for the   oil models and `gas_rate` for `forchheimer_ab`. The coefficient
    /// being   fitted need not be supplied. - `transient_bhp_history`:
    /// `rate_history`, steps `{time_hours, rate}`   with the rate in kSm³/day of
    /// the fluid's primary phase. - `transient_rate_history`: `pressure_history`,
    /// steps `{time_hours,   pressure \[MPa\]}`. - `rta_diagnostics`:
    /// `rta_history`, samples `{time_hours, rate   \[kSm³/day\], pressure
    /// \[MPa\]}`.  The three history tools need a transient `ipr_model`.
    pub inflow_model: serde_json::Value,
}

/// Arguments for [`GraphSolve::optimise_network`](crate::GraphSolve::optimise_network).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct OptimiseNetworkParams {
    /// Optimisation request: `network_payload` (a model-format network, as for
    /// `solve_network`), `variables`, `objective`, `constraints` and optional
    /// `settings`. Elements are referenced by id: `{"node_id": "<id>"}` or
    /// `{"edge_id": "<id>"}`.  - `variables`: `{id, variable_type, element,
    /// lower_bound,   upper_bound, initial_value?}` each. The control types and
    /// their   units: `choke_opening` (choke bean diameter, m; edge),
    /// `gas_lift_rate` (kSm³/day; node only, the gas-injection source),
    /// `pipe_diameter` and `pipe_roughness` (m; edge, optional   `segment_index` in
    /// the element), `source_rate` (total kSm³/day at   fixed composition; node),
    /// `source_water_cut` (percent 0-100, the   water-gas ratio on a gas fluid;
    /// node), `source_gor` (Sm³/Sm³, the   condensate-gas ratio on a gas fluid;
    /// node), `boundary_pressure`   (MPa; source or sink node, the reservoir
    /// pressure of an IPR   source), `compressor_ratio` (edge, fixed-ratio
    /// machines),   `compressor_speed` (rad/s; edge), `separator_pressure` (MPa;
    /// node),   `source_temperature` (K; node), `heater_duty` (W; edge),
    /// `pump_speed` (rpm; edge) and `pump_frequency` (Hz; edge, an ESP   drive). -
    /// `objective`: `{terms: \[...\]}`, each term tagged by `type`:
    /// `maximise_phase_rate` and `minimise_phase_rate` `{phase, elements,   weight
    /// (default 1)}`; `maximise_revenue` `{terms: \[{phase, price   (per kSm³),
    /// elements}\]}`; `minimise_pressure_drop` and   `minimise_power_consumption`
    /// `{elements, weight}`;   `minimise_deviation` `{observations: \[{element,
    /// quantity,   measured_value, weight}\]}`; `maximise_expression` and
    /// `minimise_expression` `{expression_id, weight}`. A `phase` is `oil`,
    /// `water`, `gas`,   `free_gas`, `liquid` or `total_mass` (the total volumetric
    /// rate); a   `quantity` is `{"phase_rate": "<phase>"}` or one of `pressure`,
    /// `temperature`, `pressure_drop`, `velocity`, `power`,   `pump_npsh_margin`,
    /// `pump_flow_range_margin`, `pump_motor_load`,   `pump_intake_gas_fraction`. -
    /// `constraints`: `{id, type, ...}` each, `type` one of
    /// `phase_rate_upper_bound` and `phase_rate_lower_bound` `{phase,   elements,
    /// limit \[kSm³/day\]}`; `pressure_upper_bound` and   `pressure_lower_bound`
    /// \[MPa\], `temperature_upper_bound` and   `temperature_lower_bound` \[K\],
    /// `velocity_upper_bound` \[m/s\],   `power_upper_bound` \[W\], each
    /// `{elements, limit}` on the sum over   the elements;
    /// `pump_npsh_margin_lower_bound` \[m\],   `pump_flow_range_lower_bound`,
    /// `pump_motor_load_upper_bound` and   `pump_intake_gas_fraction_upper_bound`
    /// (fractions), each `{elements,   limit}` held at every listed pump;
    /// `total_resource_limit`   `{variable_ids, limit}` on the sum of those
    /// variables, in their   unit; `expression_upper_bound` and
    /// `expression_lower_bound`   `{expression_id, limit}`, in the unit the
    /// expression's formula   gives. - `expressions` (optional): `{id, expression,
    /// operands: \[{key,   element, quantity}\]}` each, a named value for objective
    /// terms and   constraints to refer to by `expression_id`. `expression` is a
    /// formula over the operand keys with `+ - * /`, unary minus, brackets   and
    /// numbers, such as `gas / oil` or `a + b - 0.5 * c`; each operand   reads one
    /// quantity on one element, in that quantity's unit. Where a   ratio's
    /// denominator can reach zero, bound a difference instead:   `gas - 150 * oil`
    /// at most 0 in place of `gas / oil` at most 150. - `settings`: `max_iter`
    /// (default 200), `tol` (1e-4), `max_cpu_time`   (60 s), `print_level` (5),
    /// `gradient_method` (`sensitivity`, the   default, or `finite_difference`) and
    /// `degeneracy_check` (default   false; true probes the free directions at the
    /// answer and reports   flat ones in `diagnostics`, at about a network solve
    /// per variable).   `acceptable_tol` is accepted but not used: the   interior-
    /// point backend has no matching option.  The result carries `status`,
    /// `objective_value`, each variable's initial and optimised value, each
    /// constraint's value and whether it holds, `iterations`, and the solved
    /// network in `network_output`.
    pub optimisation_json: serde_json::Value,
}

/// Arguments for [`GraphSolve::partition_acid_gas_in_water`](crate::GraphSolve::partition_acid_gas_in_water).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PartitionAcidGasInWaterParams {
    /// Local total pressure in MPa
    pub pressure: f64,
    /// Local temperature in K
    pub temperature: f64,
    /// Produced-water ion analysis in mg/l
    pub water_analysis: serde_json::Value,
    /// CO2 fugacity \[bar\]. Supply this or co2_mole_fraction. The earlier name
    /// co2_fugacity is still accepted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub co2_fugacity_bar: Option<f64>,
    /// Total CO2 mass rate in the stream \[kg/s\], to report the aqueous fraction
    #[serde(skip_serializing_if = "Option::is_none")]
    pub co2_mass_rate: Option<f64>,
    /// CO2 mole fraction in the gas phase, converted to a fugacity through the
    /// NORSOK fugacity coefficient at the given pressure and temperature.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub co2_mole_fraction: Option<f64>,
    /// H2S fugacity \[bar\]. Supply this or h2s_mole_fraction. The earlier name
    /// h2s_fugacity is still accepted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub h2s_fugacity_bar: Option<f64>,
    /// Total H2S mass rate in the stream \[kg/s\], to report the aqueous fraction
    #[serde(skip_serializing_if = "Option::is_none")]
    pub h2s_mass_rate: Option<f64>,
    /// H2S mole fraction in the gas phase, converted to a partial pressure.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub h2s_mole_fraction: Option<f64>,
    /// Measured in-situ pH. Bypasses the charge-balance solve.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ph: Option<f64>,
    /// Produced-water mass rate \[kg/s\], to report the aqueous inventory as kg/day
    #[serde(skip_serializing_if = "Option::is_none")]
    pub water_mass_rate: Option<f64>,
}

/// Arguments for [`GraphSolve::rta_diagnostics`](crate::GraphSolve::rta_diagnostics).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RtaDiagnosticsParams {
    /// The inflow model (see `generate_ipr_curve` for the fields each `ipr_model`
    /// needs) plus the data the tool consumes: - matching: `test_points`, at least
    /// 2 observed points, each   `{oil_rate, gas_rate, water_rate, pressure,
    /// temperature}` with rates   in kSm³/day at standard conditions, `pressure`
    /// the measured flowing   bottom-hole pressure \[MPa\] and `temperature` \[K\].
    /// All five are   required (0 for an absent phase). The fit reads `oil_rate`
    /// for the   oil models and `gas_rate` for `forchheimer_ab`. The coefficient
    /// being   fitted need not be supplied. - `transient_bhp_history`:
    /// `rate_history`, steps `{time_hours, rate}`   with the rate in kSm³/day of
    /// the fluid's primary phase. - `transient_rate_history`: `pressure_history`,
    /// steps `{time_hours,   pressure \[MPa\]}`. - `rta_diagnostics`:
    /// `rta_history`, samples `{time_hours, rate   \[kSm³/day\], pressure
    /// \[MPa\]}`.  The three history tools need a transient `ipr_model`.
    pub inflow_model: serde_json::Value,
}

/// Arguments for [`GraphSolve::run_cce`](crate::GraphSolve::run_cce).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RunCceParams {
    /// Experiment configuration as a JSON object (or string): `composition` and
    /// then `input` (CCE, DLE, CVD, separator, swelling, gas depletion), `options`
    /// (the MMP tools) or `cases` (the regression suite). The composition is either
    /// a full composition (components with critical_pressure in MPa,
    /// binary_interactions, separation stages) or `{ "component_names": \[...\],
    /// "eos_model"?: ..., "binary_interactions"?: \[...\] }`, where each entry is a
    /// database name, a short code such as "C1", or a pseudo-component `{ "name",
    /// "molecular_weight", "specific_gravity", "boiling_point" }` (any two of the
    /// three).
    pub experiment_json: serde_json::Value,
}

/// Arguments for [`GraphSolve::run_cvd`](crate::GraphSolve::run_cvd).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RunCvdParams {
    /// Experiment configuration as a JSON object (or string): `composition` and
    /// then `input` (CCE, DLE, CVD, separator, swelling, gas depletion), `options`
    /// (the MMP tools) or `cases` (the regression suite). The composition is either
    /// a full composition (components with critical_pressure in MPa,
    /// binary_interactions, separation stages) or `{ "component_names": \[...\],
    /// "eos_model"?: ..., "binary_interactions"?: \[...\] }`, where each entry is a
    /// database name, a short code such as "C1", or a pseudo-component `{ "name",
    /// "molecular_weight", "specific_gravity", "boiling_point" }` (any two of the
    /// three).
    pub experiment_json: serde_json::Value,
}

/// Arguments for [`GraphSolve::run_dle`](crate::GraphSolve::run_dle).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RunDleParams {
    /// Experiment configuration as a JSON object (or string): `composition` and
    /// then `input` (CCE, DLE, CVD, separator, swelling, gas depletion), `options`
    /// (the MMP tools) or `cases` (the regression suite). The composition is either
    /// a full composition (components with critical_pressure in MPa,
    /// binary_interactions, separation stages) or `{ "component_names": \[...\],
    /// "eos_model"?: ..., "binary_interactions"?: \[...\] }`, where each entry is a
    /// database name, a short code such as "C1", or a pseudo-component `{ "name",
    /// "molecular_weight", "specific_gravity", "boiling_point" }` (any two of the
    /// three).
    pub experiment_json: serde_json::Value,
}

/// Arguments for [`GraphSolve::run_eos_flash`](crate::GraphSolve::run_eos_flash).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RunEosFlashParams {
    /// Feed mole fractions, one per component, summing to 1
    pub mole_fractions: Vec<f64>,
    /// Pressure in MPa
    pub pressure_mpa: f64,
    /// Binary interaction coefficient overrides; each replaces the value of its
    /// pair and the other pairs keep the database or correlation value
    #[serde(skip_serializing_if = "Option::is_none")]
    pub binary_interactions: Option<Vec<serde_json::Value>>,
    /// Component names: built-in database names in any case (see
    /// list_eos_components) or the short codes C1, C2, C3, iC4, nC4, iC5, nC5, N2,
    /// CO2, H2S, H2O, O2, H2, Ar. An unknown name is an error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub component_names: Option<Vec<String>>,
    /// Full component definitions (alternative to component_names)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub components: Option<Vec<serde_json::Value>>,
    /// Target molar enthalpy in J/mol for flash_type "ph", on the elements-zero
    /// reference state (ideal gas at 298.15 K and 0.1 MPa, formation enthalpies
    /// included). A PT flash with include_properties reports it as
    /// enthalpy_j_per_mol.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enthalpy_j_per_mol: Option<f64>,
    /// Target molar entropy in J/(mol K) for flash_type "ps", on the same reference
    /// state
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entropy_j_per_mol_k: Option<f64>,
    /// Equation of state (default PengRobinson). Gerg2008 gives single-phase gas
    /// properties with no phase split.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eos_model: Option<FlashEosModelName>,
    /// Flash specification: "pt" (default), "ph" or "ps"
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flash_type: Option<FlashTypeName>,
    /// Vapour viscosity model for the property report (default auto)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gas_viscosity_model: Option<EosViscosityModelName>,
    /// Also report each phase's density, viscosity, enthalpy, entropy, heat
    /// capacities and sound speed (default false; always on for PH, PS and
    /// Gerg2008)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_properties: Option<bool>,
    /// Liquid viscosity model for the property report (default auto)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub liquid_viscosity_model: Option<EosViscosityModelName>,
    /// Temperature in Kelvin. Required for the PT flash; for PH and PS it is an
    /// optional initial guess.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature_k: Option<f64>,
}

/// Arguments for [`GraphSolve::run_forecast`](crate::GraphSolve::run_forecast).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RunForecastParams {
    /// Forecast request: `network_payload` (a model-format network, as for
    /// `solve_network`) and `time` are required. Elements are referenced by id:
    /// `{"node_id": "<id>"}` or `{"edge_id": "<id>"}`.  - `time`: `start` (ISO-8601
    /// date or date-time), `unit` (`minutes`,   `hours`, `days` (default), `weeks`,
    /// `months`, `years`),   `timestep_duration` (default 1) and either
    /// `num_timesteps` or   `end_date`. Months and years are calendar lengths and
    /// need a   whole-number `timestep_duration`. - `engine`: omit for a plain
    /// solve each step, or `{type: solve,   solver_settings: {max_iter?,
    /// tolerance?}}`, or `{type: optimise,   variables, objective, constraints,
    /// settings, iteration_report   (default 1)}` with the `optimise_network`
    /// shapes. A `max_iter` or   `tolerance` given in `solver_settings` replaces
    /// the network's own   for each step's solve; one left out keeps the network's
    /// `solver_profile` or `solve_parameters` value (defaults 100 and   1e-4). -
    /// `updates`: time-series drivers `{id, target, trigger, driver,
    /// condition?}`. `target` is `{target: network, elements: <selector>,
    /// property: <control type as for optimise_network>}`. With the   optimise
    /// engine it may also be `{target: optimiser_control_bound,   variable_id,
    /// bound: lower | upper | initial}`, `{target:   optimiser_constraint_limit,
    /// constraint_id}` (its `limit`) or   `{target: optimiser_objective_term,
    /// term_index, field: {field:   weight} | {field: price, phase}}` (a price sets
    /// every revenue entry   of that phase in a `maximise_revenue` term); each
    /// step's   optimisation runs with the values written in, and a plain solve
    /// refuses these targets. `trigger` is `{on: time}` (x = elapsed time in
    /// `time.unit` at the start of the step), `{on: cumulative_production,   key}`
    /// or `{on: property, source: <element>, property}`. `driver` is   `{kind:
    /// constant, value}`, `{kind: linear, intercept,   slope_per_unit_time, floor?,
    /// cap?}`, `{kind: decline, decline:   exponential | hyperbolic | harmonic, qi,
    /// d, b (default 0.5)}` (d per   unit of x) or `{kind: table, xs, ys, interp:
    /// linear | step}`.   `condition` is `{compare: greater_than | less_than |
    /// greater_equal |   less_equal, threshold}`, tested on x. - `events`:
    /// `{timestep | at (ISO-8601), action}` each, `action` one   of `{action:
    /// shutdown, element: <selector>}`, `{action: startup,   element: <selector>}`,
    /// `{action: set_property, target, value}` (a   lasting override, `target` as
    /// in updates) and `{action: workover,   element: <selector>, downtime_steps,
    /// improvement_factor}` (shut in   for `downtime_steps`; the improvement factor
    /// is not yet applied). - A `<selector>` is `{select: element, element:
    /// <element>}`,   `{select: group, group: <name>}` (a key of `groups`, which
    /// maps   names to element lists) or `{select: all_pressure_sources}`. -
    /// `transient_wells`: `{node_id, rate_history: \[{time_hours, rate}\]}`   for
    /// each well whose IPR is a transient model. - `failure_policy`: `{policy:
    /// continue_with_last}` (default: a step   that fails carries the last good
    /// rates), `{policy: abort}`, or   `{policy: retry_substep, splits}` (the retry
    /// is not yet   implemented; the failed step's own rates are kept). -
    /// `result_detail`: `summary` (default), `elements` (adds each   element's
    /// results per step) or `full_snapshots` (adds the solved   network per step;
    /// very large). - `stream_results` (default true) only matters to callers that
    /// receive per-step progress; this tool returns the whole run at once.  Rates
    /// and cumulatives are keyed `node_<element id>_<phase>` (phase oil, gas, water
    /// or total) in kSm³/day and kSm³, and a `cumulative_production` trigger key
    /// names its node the same way.
    pub forecast_json: serde_json::Value,
}

/// Arguments for [`GraphSolve::run_gas_depletion`](crate::GraphSolve::run_gas_depletion).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RunGasDepletionParams {
    /// Experiment configuration as a JSON object (or string): `composition` and
    /// then `input` (CCE, DLE, CVD, separator, swelling, gas depletion), `options`
    /// (the MMP tools) or `cases` (the regression suite). The composition is either
    /// a full composition (components with critical_pressure in MPa,
    /// binary_interactions, separation stages) or `{ "component_names": \[...\],
    /// "eos_model"?: ..., "binary_interactions"?: \[...\] }`, where each entry is a
    /// database name, a short code such as "C1", or a pseudo-component `{ "name",
    /// "molecular_weight", "specific_gravity", "boiling_point" }` (any two of the
    /// three).
    pub experiment_json: serde_json::Value,
}

/// Arguments for [`GraphSolve::run_material_balance`](crate::GraphSolve::run_material_balance).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RunMaterialBalanceParams {
    /// Reservoir-system definition: `{production_zones, connections,
    /// production_history}`. Volumes are million standard m³ (MMSm³), pressures
    /// MPa.  - `production_zones`, one tank each: `id` (integer), `stoiip`
    /// \[MMSm³\], optional `giip` \[MMSm³\] for a gas cap (or `gas_cap_ratio`,
    /// the gas cap's pore volume over the oil's, in its place), `pressure` (initial
    /// reservoir pressure) \[MPa\], `temperature` \[K\], `reference_depth`   \[m\],
    /// `average_tank_porosity` and `average_tank_water_saturation`   (fractions),
    /// and `tank_fluid_data`: exactly two fluids, the   reservoir oil (`fluid_type`
    /// "oil") then the connate water   (`fluid_type` "water"), each the fluid
    /// object of   `calculate_fluid_properties`, where only `fluid_type` is
    /// required.   The oil's `dissolved_gas_ratio` sets its bubble point; a gas cap
    /// belongs with an initial `pressure` at that bubble point. Optional
    /// `initial_gas_oil_contact` and `initial_water_hydrocarbon_contact`   \[m\],
    /// `fixed_formation_compressibility` \[1/MPa\] (else estimated   from porosity)
    /// and `fixed_water_compressibility` \[1/MPa\] (else   from the water density
    /// correlation). Optional   `residual_oil_saturation` and
    /// `critical_gas_saturation` (fractions   of the pore volume, default 0): the
    /// oil and free gas at or below   them do not flow through the zone's
    /// connections. Optional   `relative_permeability`: `{oil?, gas?, water?}`,
    /// each phase either   `{exponent?, endpoint?}` (Corey: kr = endpoint·Sⁿ, S the
    /// phase's   saturation above its immobile saturation as a fraction of its
    /// range; defaults 1 and 1, a straight line) or `{table: \[\[saturation,
    /// kr\], ...\]}` (saturation a fraction of the pore volume, increasing;
    /// straight lines between rows, level beyond the ends). They set how   readily
    /// each phase leaves through connections and may take any   shape. Optional
    /// `aquifer`:   `{model: "fetkovich", aquifer_initial_pressure \[MPa\],
    /// max_influx   \[million reservoir m³\], productivity_index \[million
    /// m³/day/MPa\]}`,   or `{model: "carter_tracy" | "van_everdingen_hurst",
    /// aquifer_initial_pressure \[MPa\], aquifer_constant \[million m³/MPa\],
    /// td_per_time \[1/day\]}`.    A gas tank is a zone whose first tank fluid has
    /// `fluid_type`   "gas" (its `reference_gas_mw` the separator gas's): it is
    /// sized by   `giip` \[MMSm³ of separator gas\] and takes no `stoiip`. Optional
    /// `condensate_gas_ratio` \[Sm³/Sm³\] is the stock-tank condensate the   gas
    /// carries, which stays in the gas phase in the reservoir; the   gas fluid's
    /// `reference_oil_density` is the condensate's density   (default 780 kg/m³)
    /// and `condensate_molecular_weight` \[g/mol\] its   molecular weight (default
    /// from the density). Produced condensate   goes in `cumulative_oil_produced`.
    /// For an overpressured or compacting reservoir, any zone takes
    /// `formation_compressibility_table`: `\[\[pressure MPa,   compressibility
    /// 1/MPa\], ...\]` in place of   `fixed_formation_compressibility`, summed over
    /// the pressure drop;   and `associated_water_ratio`: water-bearing pore volume
    /// in   pressure communication with the zone (non-pay rock, a small   aquifer)
    /// as a ratio to the zone's own pore volume.    A compositional tank is a zone
    /// with `composition`:   `{component_names: \[...\] (database names) or
    /// components: \[{name,   molecular_weight?, specific_gravity?,
    /// boiling_point?}\],   mole_fractions: \[...\], eos_model? ("PengRobinson"
    /// default or   "SoaveRedlichKwong"), separator_temperatures? \[K\] and
    /// separator_pressures? \[MPa\] (one per stage, stock tank last; default   one
    /// stage at standard conditions), oil_mole_fractions?}`. Its
    /// `tank_fluid_data` holds only the water. `giip` sizes the gas by   its
    /// separator gas and the composition is the reservoir gas; with   `stoiip`
    /// alone the composition is an oil. With both, the zone is   a gas with an oil
    /// leg: the composition is the gas, and the oil is   the one in equilibrium
    /// with it at the contact (the liquid the gas   drops at its dew point;
    /// `initial_gas_oil_contact` moves the   contact pressure down the gas column
    /// from `reference_depth`),   unless `oil_mole_fractions` gives it.
    /// Compositional zones take   connections to one another, where they list the
    /// same components   in the same order: the reservoir liquid and vapour each
    /// flow with   their own composition, and a zone's `net_gas_received` is the
    /// hydrocarbon its connections have brought, counted as gas. A   connection
    /// cannot join a compositional zone to one without a   composition. -
    /// `connections`: transmissible connections between zones, each
    /// `{container1_id, container2_id, flow_coefficient,
    /// flow_potential_boundary?, flow_direction?, fluid_phase_fractions?}`.   May
    /// be empty. `flow_coefficient` is the transmissibility \[mD·m\]   (1
    /// cP·rm³/day/bar = 117.3 mD·m). Each phase flows down its own   potential: the
    /// pressure difference between the zones less the   phase's gravity head
    /// between their `reference_depth`s, the depth   each zone's pressure is given
    /// at.   `flow_potential_boundary` \[MPa\] is the threshold the potential
    /// difference must exceed before the connection flows (default   0.00069 MPa,
    /// 0.1 psi). `flow_direction`: absent for both ways, 0   closed, 1 first zone
    /// to second only, 2 second to first only.   `fluid_phase_fractions`: the
    /// connection's relative permeabilities   to \[gas, oil, water\], each 0 to 1;
    /// absent, each phase's is its   share of the upstream zone's mobile pore
    /// volume. - `production_history`: `{production_zone_id, production_start_date,
    /// data_points}` per zone, each data point `{production_date,   time_days?,
    /// reservoir_pressure? (a measured pressure \[MPa\], reported   against the
    /// balanced one), reservoir_pressure_sigma? (its   uncertainty \[MPa\], which
    /// match_material_balance reads), cumulative_oil_produced,
    /// cumulative_gas_produced, cumulative_water_produced,
    /// cumulative_water_injected, cumulative_gas_injected}` with the   cumulatives
    /// in MMSm³, each counted from the start of production.  A zone's aquifer
    /// answers the tank's own pressure history: its cumulative influx We is solved
    /// with each date's pressure, which needs the points in time order. Without
    /// `aquifer` there is no water influx in the balance. Connected zones are
    /// marched through time together, with cumulatives taken as straight lines
    /// between a zone's dates; every connected zone is reported, a zone with no
    /// history at the others' dates, and each point carries what the connections
    /// have brought the zone (`net_oil_received`, `net_gas_received`,
    /// `net_water_received` \[MMSm³\]). The result is, per zone and date, the
    /// balanced reservoir pressure, the PVT at it (Bo, Bg, Bw, Rs, bubble point,
    /// compressibilities), saturations, the Havlena-Odeh terms F, Eo, Eg and Efw,
    /// the aquifer influx `we`, and the recovery factor Np/N. Rs follows the
    /// pressure below the bubble point. A date the tank cannot balance fails the
    /// call; inconsistent inputs are reported in `warnings`.  Gas and compositional
    /// zones also report `z_factor` (both phases together where there are two),
    /// `p_over_z` \[MPa\], `condensate_gas_ratio` (the reservoir gas's surface
    /// yield), `gas_equivalent_produced` and `gas_equivalent_in_place` \[MMSm³, the
    /// condensate counted as gas\]. A gas tank's F, Eg and Efw are per unit of gas,
    /// so F = G·(Eg + Efw) + We. A compositional zone flashes its contents at each
    /// pressure: `so` is the liquid saturation (condensate dropped below the dew
    /// point, or the oil leg), `bo`, `rs` and `bg` are those of the phases present,
    /// and F, Eo and Eg are null. Its produced gas and oil are taken from the
    /// reservoir vapour and liquid in the amounts that give both at the surface;
    /// `oil_unmatched` and `gas_unmatched` \[MMSm³\] are what of the history the
    /// phases could not give (a condensate yield below the reservoir gas's shows as
    /// `oil_unmatched` below zero). Its history is marched in time order and its
    /// cumulatives must not fall.
    pub reservoir_json: serde_json::Value,
}

/// Arguments for [`GraphSolve::run_mmp_probe`](crate::GraphSolve::run_mmp_probe).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RunMmpProbeParams {
    /// Experiment configuration as a JSON object (or string): `composition` and
    /// then `input` (CCE, DLE, CVD, separator, swelling, gas depletion), `options`
    /// (the MMP tools) or `cases` (the regression suite). The composition is either
    /// a full composition (components with critical_pressure in MPa,
    /// binary_interactions, separation stages) or `{ "component_names": \[...\],
    /// "eos_model"?: ..., "binary_interactions"?: \[...\] }`, where each entry is a
    /// database name, a short code such as "C1", or a pseudo-component `{ "name",
    /// "molecular_weight", "specific_gravity", "boiling_point" }` (any two of the
    /// three).
    pub experiment_json: serde_json::Value,
}

/// Arguments for [`GraphSolve::run_molecule_tracking`](crate::GraphSolve::run_molecule_tracking).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RunMoleculeTrackingParams {
    /// Array of fluid rows (array or JSON string) holding the equation-of-state
    /// fluids the sources reference: `{id, model_type: "equation_of_state", model:
    /// {eos_type, eos_parameters: {components, mole_fractions}}}`. Each component
    /// carries its full properties: `molar_mass` \[g/mol\], `critical_temperature`
    /// \[K\], `critical_pressure` \[MPa\], `critical_volume` \[m^3/mol\],
    /// `acentric_factor` and `specific_gravity`.
    pub fluids_json: serde_json::Value,
    /// The reply of `solve_network` (object or JSON string): the elements with
    /// their `results`, and `solve_data`. Every source needs
    /// `source_sink_data.reference_fluid_id` naming an equation-of-state fluid in
    /// `fluids_json`.
    pub solved_network_json: serde_json::Value,
}

/// Arguments for [`GraphSolve::run_nodal_study`](crate::GraphSolve::run_nodal_study).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RunNodalStudyParams {
    /// Nodal-study request: `network_payload` (a model-format network, as for
    /// `solve_network`), `node_id` (the element id of a
    /// `pressure_dependent_source`) and `rate_phase` (`oil`, `gas`, `water`,
    /// `free_gas`, `liquid` or `total_mass`: the rate axis of both curves).
    /// Optional: `ipr_pressure_min` \[MPa\] (default 0.1), `ipr_pressure_max`
    /// \[MPa\] (default the well's reservoir pressure) and `ipr_n_points` (default
    /// 30); `vlp_rate_min` and `vlp_rate_max` \[kSm³/day of rate_phase\] (default 5
    /// % and 110 % of the IPR's open-flow rate) and `vlp_n_points` (default 15,
    /// each a network solve); `vlp_coupling`, either `coupled` (default: the other
    /// wells stay on their IPRs and rebalance at every VLP point) or `isolated`
    /// (the other wells are held at their rates from one base solve, so the curve
    /// is this well's own outflow); `compute_operating_point` (default true);
    /// `sensitivity`, `{variable_type, element, values}` with a control type as for
    /// `optimise_network` and up to 5 values (any further values are ignored), each
    /// adding an IPR and VLP overlay.  Returns `ipr` and `vlp` curves of `{pressure
    /// \[MPa\], rate \[kSm³/day\]}` (each VLP point flagged `converged`), the
    /// stable `operating_point` (the highest-rate crossing where the VLP rises
    /// through the IPR), an `unstable_operating_point` when the VLP also falls
    /// through the IPR at a lower rate (the left-hand crossing of a J-shaped VLP,
    /// where the well loads up; it alone means the well cannot flow stably), the
    /// open-flow rate `aofp`, the reservoir pressure used and any sensitivity
    /// overlays.
    pub nodal_json: serde_json::Value,
}

/// Arguments for [`GraphSolve::run_parametric_study`](crate::GraphSolve::run_parametric_study).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RunParametricStudyParams {
    /// Parametric-study request: `network_payload` (a model-format network, as for
    /// `solve_network`), `parameters`, `outputs` and `study`. Elements are
    /// referenced by id: `{"node_id": "<id>"}` or `{"edge_id": "<id>"}`.  -
    /// `parameters`: `{id, variable_type, element, base_value, sweep?,
    /// distribution?}` each. `variable_type` is a control type as for
    /// `optimise_network` (for example `choke_opening`,   `boundary_pressure`,
    /// `source_rate`), in that control's unit.   `sweep` is `{min, max, steps
    /// (default 20), scale: linear (default)   or logarithmic}`; without it a sweep
    /// spans base_value ±20 % in 20   steps. `distribution` (Monte Carlo) is
    /// `{dist_type: normal, mean,   std_dev}`, `{dist_type: uniform, min, max}`,
    /// `{dist_type:   log_normal, mean, std_dev}` or `{dist_type: triangular, min,
    /// mode,   max}`. - `outputs`: `{id, quantity, element}` each, with a quantity
    /// as for   `optimise_network`: `{"phase_rate": "oil"}` (kSm³/day), `pressure`,
    /// `temperature`, `pressure_drop`, `velocity`, `power`, ... - `study`, tagged
    /// by `type`: `single_variable_sweep` (each parameter   swept alone, the others
    /// at base); `tornado_chart` with   `variation_percent` (default 10) and
    /// `steps` per side (default 1);   `two_factor_grid` with `param_a`, `param_b`,
    /// `steps_a`, `steps_b`   (default 20 each); `monte_carlo` with `n_samples`,
    /// `sampling`   (`latin_hypercube` default, `random`, `sobol`), `seed`,
    /// `n_bins`   (default by Sturges' rule), `compute_sobol` (Saltelli indices,
    /// n_samples·(parameters + 2) solves) and `correlations` `\[{param_a,
    /// param_b, coefficient}\]` (not with compute_sobol); `envelope_map`   with
    /// `param_a`, `param_b`, `steps_a`, `steps_b` (default 20 each)   and
    /// `constraints` `\[{id, output_id, upper_limit?, lower_limit?}\]`.  The result
    /// carries `samples` (every run's parameter values, outputs and convergence)
    /// and the study's own block: `sweep`, `tornado`, `grid`, `envelope`, or for
    /// Monte Carlo `statistics` (per output mean, std_dev, p10, p50, p90, min, max,
    /// where p10 is the 10th percentile, plus histograms, CDFs and sensitivity
    /// indices).
    pub study_json: serde_json::Value,
}

/// Arguments for [`GraphSolve::run_process_graph`](crate::GraphSolve::run_process_graph).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RunProcessGraphParams {
    /// Process graph as a JSON object (or string): `{ "composition": ..., "graph":
    /// { "n_components", "eos_model", "nodes", "edges" } }`. Node kinds are Source
    /// (z, moles, optional target_gor / oil_rate / gas_rate / composition),
    /// Separator (t_k, p_mpa), Mixer, Splitter (edge fractions) and Sink
    /// (calculations: AverageMW, ReidVaporPressure); there are no heaters or
    /// compressors. Totals are reported for the sinks whose ids are `gas` and
    /// `oil`. A composition is either a full composition or `{ "component_names":
    /// \[...\], "eos_model"? }`.
    pub process_graph_json: serde_json::Value,
}

/// Arguments for [`GraphSolve::run_pvt_regression_suite`](crate::GraphSolve::run_pvt_regression_suite).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RunPvtRegressionSuiteParams {
    /// Experiment configuration as a JSON object (or string): `composition` and
    /// then `input` (CCE, DLE, CVD, separator, swelling, gas depletion), `options`
    /// (the MMP tools) or `cases` (the regression suite). The composition is either
    /// a full composition (components with critical_pressure in MPa,
    /// binary_interactions, separation stages) or `{ "component_names": \[...\],
    /// "eos_model"?: ..., "binary_interactions"?: \[...\] }`, where each entry is a
    /// database name, a short code such as "C1", or a pseudo-component `{ "name",
    /// "molecular_weight", "specific_gravity", "boiling_point" }` (any two of the
    /// three).
    pub experiment_json: serde_json::Value,
}

/// Arguments for [`GraphSolve::run_separator_test`](crate::GraphSolve::run_separator_test).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RunSeparatorTestParams {
    /// Experiment configuration as a JSON object (or string): `composition` and
    /// then `input` (CCE, DLE, CVD, separator, swelling, gas depletion), `options`
    /// (the MMP tools) or `cases` (the regression suite). The composition is either
    /// a full composition (components with critical_pressure in MPa,
    /// binary_interactions, separation stages) or `{ "component_names": \[...\],
    /// "eos_model"?: ..., "binary_interactions"?: \[...\] }`, where each entry is a
    /// database name, a short code such as "C1", or a pseudo-component `{ "name",
    /// "molecular_weight", "specific_gravity", "boiling_point" }` (any two of the
    /// three).
    pub experiment_json: serde_json::Value,
}

/// Arguments for [`GraphSolve::run_swelling_test`](crate::GraphSolve::run_swelling_test).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RunSwellingTestParams {
    /// Experiment configuration as a JSON object (or string): `composition` and
    /// then `input` (CCE, DLE, CVD, separator, swelling, gas depletion), `options`
    /// (the MMP tools) or `cases` (the regression suite). The composition is either
    /// a full composition (components with critical_pressure in MPa,
    /// binary_interactions, separation stages) or `{ "component_names": \[...\],
    /// "eos_model"?: ..., "binary_interactions"?: \[...\] }`, where each entry is a
    /// database name, a short code such as "C1", or a pseudo-component `{ "name",
    /// "molecular_weight", "specific_gravity", "boiling_point" }` (any two of the
    /// three).
    pub experiment_json: serde_json::Value,
}

/// Arguments for [`GraphSolve::run_transient_field`](crate::GraphSolve::run_transient_field).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RunTransientFieldParams {
    /// Transient request, as a JSON object or a JSON string. Pressure MPa, rates
    /// kSm3/day at standard conditions, temperature K, lengths m.  Pipe and fluid,
    /// in one of three forms: - Line: `fluids` (network fluid entries), a `source`
    /// node, a `line` of   edges listed INLET FIRST and a `sink` node, each block
    /// in the network   solver's schema. `source` is `{"node_type":
    /// "fixed_rate_source",   "source_sink_data": {...}}` (its `fixed_rate`, cuts
    /// or `phase_rates`   split as a network solve splits them;
    /// `inlet_temperature`) or a   `pressure_dependent_source` with `inflow`, an
    /// engine inflow model   (`"table"` with `ipr_table` taken point for point, the
    /// points'   temperatures unused; any other model tabulated). Each `line` edge
    /// is   `{"edge_type": "pipe", "pipe_data": {...}}`, its `pipe_geometry` from
    /// the edge's target end, with `injection` calculation points as   gas-lift
    /// points at their measured depth; a `choke` edge with   `choke_data` may close
    /// the line as the outlet choke. `sink` is a   `fixed_pressure_sink` whose
    /// `boundary_pressure` is the outlet   pressure. Field, Flux and Wave all take
    /// it, except that only Field   takes a well inflow or gas lift, and Flux needs
    /// a pressure outlet at   t = 0. - Network: `network_payload` (a model-format
    /// network: `format`,   `elements`, `fluids`, `sources`) and `path`:
    /// `{"select": "edges",   "edges": \[{"edge_id": "<id>"}, ...\]}`, the pipe
    /// edges of one route   listed INLET FIRST. They are joined in that order and
    /// not checked for   continuity; each keeps its drawn direction (`source`
    /// upstream) with   its `pipe_geometry` laid out as a network solve lays it,
    /// from the   `target` end to the `source` end, the inlet at the last listed
    /// segment (survey stations by measured depth). Only the geometry and   the
    /// fluid are read from the network: the fluid named by the first   edge's
    /// source node, or the only fluid. An annulus or a restriction   segment is
    /// refused. - Bare: `segments` listed OUTLET FIRST, and `fluid`, a network
    /// fluid   entry `{id, model_type, model}`. A segment has `pipe_length` m,
    /// `pipe_diameter` m and `pipe_angle` in degrees from vertical along the   flow
    /// (0 flowing up, 90 horizontal, 180 flowing down), and optionally
    /// `pipe_roughness` m (default 4.6e-5), `max_cell_length` m (this   segment
    /// only), and `surrounding_temperature` K with   `heat_transfer_coefficient`
    /// W/(m2 K) (both, for heat exchange).  Every fluid is baked once into a (P, T)
    /// table from the engine's own fluid model: a black-oil or table fluid's
    /// `fluid_type`, correlation choices, `pvt_table` and `salinity` are honoured
    /// (`reference_oil_density` and `reference_gas_mw` are required), an equation-
    /// of-state fluid's water takes `pvt.salinity_ppm`.  `flow_model` (optional):
    /// omitted, every scheme runs the TRICKLE three-phase structure; `trickle` runs
    /// TRICKLE with the water on its own velocity (Field: its own field and
    /// momentum row, and `oil_holdup`, `water_holdup`, `oil_velocity`,
    /// `water_velocity` returned); `goat` runs GOAT's two-fluid closure on one
    /// lumped liquid through the same structure; `tfs` Wave's two-fluid friction at
    /// the boundary rates with the drift-flux gas velocity (Wave only; Flux and
    /// Field refuse it).  `time`: `total` in `unit` (`seconds`, `minutes`, `hours`
    /// or `days`; default `hours`), and `record_interval_s`, the recording interval
    /// in seconds whatever the unit (default 30).  `boundary`, the state at t = 0:
    /// `outlet_pressure` MPa (for a choke, the pressure downstream of it); inlet
    /// `oil_rate`, `water_rate` and `gas_rate` kSm3/day, where `gas_rate` is the
    /// total gas, dissolved included, and an omitted rate is 0; `inlet_temperature`
    /// K; `water_salinity` ppm of the water entering; and `outlet`: `{"type":
    /// "pressure"}` (default), `{"type": "closed"}` or `{"type": "choke", "area":
    /// <m2>, "cd": <default 0.84>, "downstream_resistance": {"gas": <Pa per Sm3/s>,
    /// "liquid": <Pa per Sm3/s>}}` (the resistance optional, Field only: the choke
    /// then discharges against `outlet_pressure` plus the resistances times the
    /// free gas and the liquid through it, as a line to a separator does). In the
    /// network and bare forms `outlet_pressure`, `inlet_temperature` and a non-zero
    /// rate are required; nothing is taken from the network's nodes. In the line
    /// form the nodes give them: `boundary` then adds the outlet type,
    /// `water_salinity` and `lift_gas_rate`, and may give the pressure or
    /// temperature only where the nodes do not; a line's rates are always its
    /// source's. The run starts from the steady state of this boundary, and
    /// Graphsolve-Flux needs a `pressure` outlet at t = 0.  `schedule`: `\[{"at":
    /// <time in time.unit>, "set": {<boundary fields>}}\]`. Fields not set carry
    /// forward. Rates, `outlet_pressure`, choke `area` and `water_salinity` ramp
    /// linearly from the previous event (t = 0 counts as one), so a lone event at
    /// 0.5 h is a 30-minute ramp starting at t = 0; a `water_salinity` first given
    /// at a later event ramps from the fluid's own salinity. `inlet_temperature`,
    /// choke `cd` and the outlet `type` step at the event. For a step in a ramped
    /// value, add an event with an empty `set` at the same `at`, listed first. The
    /// outlet and the inlet rates are the only valve controls: close the outlet for
    /// a valve slam, set the rates to 0 for a shut-in. In the line form a `set`
    /// takes `source` (fields of `source_sink_data`, carried forward and split
    /// again) and `sink` (`boundary_pressure`) in place of rates and
    /// `outlet_pressure`.  `results`: `detail` is `summary` (default: pressure,
    /// gas_fraction and mixture_velocity at the outlet and inlet cells), `profiles`
    /// (the `variables` listed, default those three, at every `cell_stride`-th cell
    /// plus both ends, or at the `cells` listed by index from 0 at the outlet) or
    /// `full` (every variable the scheme carries, every cell; `variables`,
    /// `cell_stride` and `cells` are ignored). Variables: pressure, temperature,
    /// gas_fraction, liquid_holdup, gas_velocity, liquid_velocity,
    /// mixture_velocity, mixture_density, oil_fraction, salinity, solution_gor,
    /// sound_speed, oil_holdup, water_holdup, oil_velocity, water_velocity.
    /// Responses over about two million values are refused.  `discretisation`:
    /// `max_cell_length` m (default 50).  `pvt`: the table's `p_min_mpa`,
    /// `p_max_mpa`, `t_min_k` and `t_max_k` (inferred from the geometry and the t =
    /// 0 boundary when omitted; the schemes hold their states inside the box, so
    /// widen it for a run that may leave it), `pressure_nodes` (default 240),
    /// `temperature_nodes` (default 36) and, for an equation-of-state fluid,
    /// `salinity_ppm` of its water.  `gas_transfer`: how gas moves between solution
    /// and the free phase, `{"liberation": <rate>, "dissolution": <rate>}`, each
    /// `"none"`, `"instant"` or `{"time_constant_s": <s>}`. Omitted, gas comes out
    /// of solution at once and never dissolves again. Field and Flux take any
    /// setting (Field takes `instant` as a 1 s relaxation); Wave's is fixed at the
    /// default. Whatever is set, the steady state the run starts from holds the oil
    /// at saturation.  `closure` (every scheme; each field optional, its default
    /// the closure's own): `emulsion` (true: the emulsion viscosity for mixed
    /// liquids; false, the linear mix), `oil_water_slip` (true: drops of one liquid
    /// drift through the other), `inversion_water_cut` (the water cut at phase
    /// inversion, in place of the viscosity-ratio estimate), `oil_water_interface`
    /// (`faster_layer`, the default, or `wavy`: the oil-water interfacial law of
    /// stratified layers), `dispersed_cap` (default 1: an upper bound on the share
    /// of the dispersed liquid held as drops; less keeps the rest in a layer at its
    /// own velocity, a study of a liquid left behind), `noslip_froude` (default
    /// \[4, 18\]: the band of drift Froude number over which the slug unit tends to
    /// the no-slip mixture; raised, say \[40, 180\], the unit keeps its slip at
    /// speed and its film falls back as churn flow does, a study of a riser's
    /// liquid) and, Field and Flux, `zone_band` (default \[0.001, 0.05\]: the
    /// holdup band over which a liquid zone's momentum row blends from riding its
    /// carrier to its own force balance; a thin water layer rides the oil below its
    /// top), `regime_screens` (default false: skip the closures the transition
    /// criteria rule out), the kernel's numbers given beside them
    /// (`malnes_coefficient` 83, `bubble_c0` 1.2, `bubble_drift_coefficient` 0.35,
    /// `body_gas_drift_m_s` 0.2, `distributed_limit` \[1.5, 3\],
    /// `film_lift_angle_floor` 0.3, `annular_onset` \[1, 1.5\],
    /// `taylor_film_friction` 0.005, `dense_gas_film_friction` 30,
    /// `entrainment_cap` 0.35, `wave_friction` {coefficient 15, onset_velocity_m_s
    /// 5, density_cap 4}, `kh_band` \[0.8, 1.25\]), Flux's `deposition_coefficient`
    /// (2.3e-4) and Field's `drop_relaxation_transits` (1). None of these is a
    /// calibrated setting: omitted, every scheme runs the closure as calibrated,
    /// and a value out of range or on the wrong scheme is refused by name.
    /// `slug_capturing`: true (Field only, default false) runs the closure's
    /// separated flow alone, so slugs form on the grid as cells that fill with
    /// liquid; it needs cells of the order of the pipe diameter. `slug_tracking`
    /// (Field only, a single line, default off): `{}` or `{"train_unit_length_m":
    /// 300, "max_body_holdup": 0.9, "min_birth_cells": 3, "site_window_m": 1000,
    /// "birth_setback_m": 200, "wake_amplitude": 8, "wake_decay": 1.06,
    /// "min_length_d": 1, "length_spread": 0.5, "seed_level_cos": 0.3, "seed": 1}`
    /// tracks slug bodies as objects on a coarse grid (cells of tens of diameters):
    /// where the closure holds a slug unit the grid carries the separated flow and
    /// the bodies ride on it, born at the unit's onset, laid along the line at the
    /// start one per `train_unit_length_m`, released to the grid's own closure
    /// where the closure holds no unit (a riser). It costs several times a plain
    /// run; the response adds `tracked_slugs`: `events` (born, merged, died, left,
    /// released, each with `t_s`, `id`, `x_m` from the outlet and `length_m`) and
    /// `snapshots` at each record (`id`, `front_m`, `tail_m`, `u_tail`, `u_front`,
    /// `holdup_mean` per body). `steps`: Field takes `dt_s`, `dt_min_s`,
    /// `dt_max_s`, `max_holdup_change` (default 0.1) and `max_pressure_change`
    /// (default 0.05) per step; Flux takes `dt_s` alone; Wave's step is set by its
    /// CFL limit and it refuses `steps`.  `equipment` (Field only):
    /// `inlet_gas_volume` m3 of gas behind the inlet at its pressure; `well`,
    /// `{"type": "table", "points": \[{"pressure", "oil_rate", "gas_rate",
    /// "water_rate"}\]}` (MPa, kSm3/day; the highest pressure is where it stops;
    /// above it the reservoir takes fluid back along the last segment) or `{"type":
    /// "inflow_model", "inflow": <engine inflow input with its fluid>, "points":
    /// <default 60>}`, the inlet rates then following the inlet pressure and the
    /// boundary's rates ignored; `gas_lift`, `\[{"distance_from_inlet" m,
    /// "temperature" K, "valve": {"annulus_volume" m3, "port_area" m2, "cd"}}\]`
    /// supplied by `boundary.lift_gas_rate` (kSm3/day per point, schedulable), into
    /// the tubing or, with a valve, into the annulus, which passes it one way and
    /// chokes at a pressure ratio of 0.55; `separator`, `{"volume" m3, "gas":
    /// {"type": "held_pressure"} or {"type": "valve", "area" m2, "cd"},
    /// "level_set_point" (share), "drain_gain" 1/s}`, whose gas leaves against
    /// `outlet_pressure`. The run then returns `equipment`: inlet rates, lift gas,
    /// annulus pressures and the separator's pressure, level and outflows.  Every
    /// scheme works inside the pressure and temperature box its fluid was baked
    /// over: Wave clamps a cell to it, Flux refuses a step that would leave it and
    /// retries shorter (a step accepted at the shortest length is counted in
    /// `failed_steps`), and Field treats a state outside it as a failed step.
    /// Solver options other than `flow_model`, `steps`, `gas_transfer`, `closure`,
    /// `slug_capturing`, `slug_tracking` and `equipment` cannot be set. `solver` is
    /// set from the tool. Graphsolve-Field also takes a network (gathering and
    /// splitting, one outlet or several, `boundary.outlets`): `network_payload`
    /// with `network.branches` (each `{name, path}`), or bare `branches` (each
    /// `{name, segments, downstream, upstream}`) with `fluid`, and `sources` (each
    /// `{branch, oil_rate, water_rate, gas_rate, inlet_temperature, well}`).  The
    /// result is `stats` (cells, length_m, simulated_s, steps, ...) and
    /// `recording`: `geometry` of the recorded cells, `time_s`, `n_cells`, and
    /// `series` of `{variable, unit, values}` with `values\[sample * n_cells +
    /// cell\]`.
    pub transient_json: serde_json::Value,
}

/// Arguments for [`GraphSolve::run_transient_flux`](crate::GraphSolve::run_transient_flux).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RunTransientFluxParams {
    /// Transient request, as a JSON object or a JSON string. Pressure MPa, rates
    /// kSm3/day at standard conditions, temperature K, lengths m.  Pipe and fluid,
    /// in one of three forms: - Line: `fluids` (network fluid entries), a `source`
    /// node, a `line` of   edges listed INLET FIRST and a `sink` node, each block
    /// in the network   solver's schema. `source` is `{"node_type":
    /// "fixed_rate_source",   "source_sink_data": {...}}` (its `fixed_rate`, cuts
    /// or `phase_rates`   split as a network solve splits them;
    /// `inlet_temperature`) or a   `pressure_dependent_source` with `inflow`, an
    /// engine inflow model   (`"table"` with `ipr_table` taken point for point, the
    /// points'   temperatures unused; any other model tabulated). Each `line` edge
    /// is   `{"edge_type": "pipe", "pipe_data": {...}}`, its `pipe_geometry` from
    /// the edge's target end, with `injection` calculation points as   gas-lift
    /// points at their measured depth; a `choke` edge with   `choke_data` may close
    /// the line as the outlet choke. `sink` is a   `fixed_pressure_sink` whose
    /// `boundary_pressure` is the outlet   pressure. Field, Flux and Wave all take
    /// it, except that only Field   takes a well inflow or gas lift, and Flux needs
    /// a pressure outlet at   t = 0. - Network: `network_payload` (a model-format
    /// network: `format`,   `elements`, `fluids`, `sources`) and `path`:
    /// `{"select": "edges",   "edges": \[{"edge_id": "<id>"}, ...\]}`, the pipe
    /// edges of one route   listed INLET FIRST. They are joined in that order and
    /// not checked for   continuity; each keeps its drawn direction (`source`
    /// upstream) with   its `pipe_geometry` laid out as a network solve lays it,
    /// from the   `target` end to the `source` end, the inlet at the last listed
    /// segment (survey stations by measured depth). Only the geometry and   the
    /// fluid are read from the network: the fluid named by the first   edge's
    /// source node, or the only fluid. An annulus or a restriction   segment is
    /// refused. - Bare: `segments` listed OUTLET FIRST, and `fluid`, a network
    /// fluid   entry `{id, model_type, model}`. A segment has `pipe_length` m,
    /// `pipe_diameter` m and `pipe_angle` in degrees from vertical along the   flow
    /// (0 flowing up, 90 horizontal, 180 flowing down), and optionally
    /// `pipe_roughness` m (default 4.6e-5), `max_cell_length` m (this   segment
    /// only), and `surrounding_temperature` K with   `heat_transfer_coefficient`
    /// W/(m2 K) (both, for heat exchange).  Every fluid is baked once into a (P, T)
    /// table from the engine's own fluid model: a black-oil or table fluid's
    /// `fluid_type`, correlation choices, `pvt_table` and `salinity` are honoured
    /// (`reference_oil_density` and `reference_gas_mw` are required), an equation-
    /// of-state fluid's water takes `pvt.salinity_ppm`.  `flow_model` (optional):
    /// omitted, every scheme runs the TRICKLE three-phase structure; `trickle` runs
    /// TRICKLE with the water on its own velocity (Field: its own field and
    /// momentum row, and `oil_holdup`, `water_holdup`, `oil_velocity`,
    /// `water_velocity` returned); `goat` runs GOAT's two-fluid closure on one
    /// lumped liquid through the same structure; `tfs` Wave's two-fluid friction at
    /// the boundary rates with the drift-flux gas velocity (Wave only; Flux and
    /// Field refuse it).  `time`: `total` in `unit` (`seconds`, `minutes`, `hours`
    /// or `days`; default `hours`), and `record_interval_s`, the recording interval
    /// in seconds whatever the unit (default 30).  `boundary`, the state at t = 0:
    /// `outlet_pressure` MPa (for a choke, the pressure downstream of it); inlet
    /// `oil_rate`, `water_rate` and `gas_rate` kSm3/day, where `gas_rate` is the
    /// total gas, dissolved included, and an omitted rate is 0; `inlet_temperature`
    /// K; `water_salinity` ppm of the water entering; and `outlet`: `{"type":
    /// "pressure"}` (default), `{"type": "closed"}` or `{"type": "choke", "area":
    /// <m2>, "cd": <default 0.84>, "downstream_resistance": {"gas": <Pa per Sm3/s>,
    /// "liquid": <Pa per Sm3/s>}}` (the resistance optional, Field only: the choke
    /// then discharges against `outlet_pressure` plus the resistances times the
    /// free gas and the liquid through it, as a line to a separator does). In the
    /// network and bare forms `outlet_pressure`, `inlet_temperature` and a non-zero
    /// rate are required; nothing is taken from the network's nodes. In the line
    /// form the nodes give them: `boundary` then adds the outlet type,
    /// `water_salinity` and `lift_gas_rate`, and may give the pressure or
    /// temperature only where the nodes do not; a line's rates are always its
    /// source's. The run starts from the steady state of this boundary, and
    /// Graphsolve-Flux needs a `pressure` outlet at t = 0.  `schedule`: `\[{"at":
    /// <time in time.unit>, "set": {<boundary fields>}}\]`. Fields not set carry
    /// forward. Rates, `outlet_pressure`, choke `area` and `water_salinity` ramp
    /// linearly from the previous event (t = 0 counts as one), so a lone event at
    /// 0.5 h is a 30-minute ramp starting at t = 0; a `water_salinity` first given
    /// at a later event ramps from the fluid's own salinity. `inlet_temperature`,
    /// choke `cd` and the outlet `type` step at the event. For a step in a ramped
    /// value, add an event with an empty `set` at the same `at`, listed first. The
    /// outlet and the inlet rates are the only valve controls: close the outlet for
    /// a valve slam, set the rates to 0 for a shut-in. In the line form a `set`
    /// takes `source` (fields of `source_sink_data`, carried forward and split
    /// again) and `sink` (`boundary_pressure`) in place of rates and
    /// `outlet_pressure`.  `results`: `detail` is `summary` (default: pressure,
    /// gas_fraction and mixture_velocity at the outlet and inlet cells), `profiles`
    /// (the `variables` listed, default those three, at every `cell_stride`-th cell
    /// plus both ends, or at the `cells` listed by index from 0 at the outlet) or
    /// `full` (every variable the scheme carries, every cell; `variables`,
    /// `cell_stride` and `cells` are ignored). Variables: pressure, temperature,
    /// gas_fraction, liquid_holdup, gas_velocity, liquid_velocity,
    /// mixture_velocity, mixture_density, oil_fraction, salinity, solution_gor,
    /// sound_speed, oil_holdup, water_holdup, oil_velocity, water_velocity.
    /// Responses over about two million values are refused.  `discretisation`:
    /// `max_cell_length` m (default 50).  `pvt`: the table's `p_min_mpa`,
    /// `p_max_mpa`, `t_min_k` and `t_max_k` (inferred from the geometry and the t =
    /// 0 boundary when omitted; the schemes hold their states inside the box, so
    /// widen it for a run that may leave it), `pressure_nodes` (default 240),
    /// `temperature_nodes` (default 36) and, for an equation-of-state fluid,
    /// `salinity_ppm` of its water.  `gas_transfer`: how gas moves between solution
    /// and the free phase, `{"liberation": <rate>, "dissolution": <rate>}`, each
    /// `"none"`, `"instant"` or `{"time_constant_s": <s>}`. Omitted, gas comes out
    /// of solution at once and never dissolves again. Field and Flux take any
    /// setting (Field takes `instant` as a 1 s relaxation); Wave's is fixed at the
    /// default. Whatever is set, the steady state the run starts from holds the oil
    /// at saturation.  `closure` (every scheme; each field optional, its default
    /// the closure's own): `emulsion` (true: the emulsion viscosity for mixed
    /// liquids; false, the linear mix), `oil_water_slip` (true: drops of one liquid
    /// drift through the other), `inversion_water_cut` (the water cut at phase
    /// inversion, in place of the viscosity-ratio estimate), `oil_water_interface`
    /// (`faster_layer`, the default, or `wavy`: the oil-water interfacial law of
    /// stratified layers), `dispersed_cap` (default 1: an upper bound on the share
    /// of the dispersed liquid held as drops; less keeps the rest in a layer at its
    /// own velocity, a study of a liquid left behind), `noslip_froude` (default
    /// \[4, 18\]: the band of drift Froude number over which the slug unit tends to
    /// the no-slip mixture; raised, say \[40, 180\], the unit keeps its slip at
    /// speed and its film falls back as churn flow does, a study of a riser's
    /// liquid) and, Field and Flux, `zone_band` (default \[0.001, 0.05\]: the
    /// holdup band over which a liquid zone's momentum row blends from riding its
    /// carrier to its own force balance; a thin water layer rides the oil below its
    /// top), `regime_screens` (default false: skip the closures the transition
    /// criteria rule out), the kernel's numbers given beside them
    /// (`malnes_coefficient` 83, `bubble_c0` 1.2, `bubble_drift_coefficient` 0.35,
    /// `body_gas_drift_m_s` 0.2, `distributed_limit` \[1.5, 3\],
    /// `film_lift_angle_floor` 0.3, `annular_onset` \[1, 1.5\],
    /// `taylor_film_friction` 0.005, `dense_gas_film_friction` 30,
    /// `entrainment_cap` 0.35, `wave_friction` {coefficient 15, onset_velocity_m_s
    /// 5, density_cap 4}, `kh_band` \[0.8, 1.25\]), Flux's `deposition_coefficient`
    /// (2.3e-4) and Field's `drop_relaxation_transits` (1). None of these is a
    /// calibrated setting: omitted, every scheme runs the closure as calibrated,
    /// and a value out of range or on the wrong scheme is refused by name.
    /// `slug_capturing`: true (Field only, default false) runs the closure's
    /// separated flow alone, so slugs form on the grid as cells that fill with
    /// liquid; it needs cells of the order of the pipe diameter. `slug_tracking`
    /// (Field only, a single line, default off): `{}` or `{"train_unit_length_m":
    /// 300, "max_body_holdup": 0.9, "min_birth_cells": 3, "site_window_m": 1000,
    /// "birth_setback_m": 200, "wake_amplitude": 8, "wake_decay": 1.06,
    /// "min_length_d": 1, "length_spread": 0.5, "seed_level_cos": 0.3, "seed": 1}`
    /// tracks slug bodies as objects on a coarse grid (cells of tens of diameters):
    /// where the closure holds a slug unit the grid carries the separated flow and
    /// the bodies ride on it, born at the unit's onset, laid along the line at the
    /// start one per `train_unit_length_m`, released to the grid's own closure
    /// where the closure holds no unit (a riser). It costs several times a plain
    /// run; the response adds `tracked_slugs`: `events` (born, merged, died, left,
    /// released, each with `t_s`, `id`, `x_m` from the outlet and `length_m`) and
    /// `snapshots` at each record (`id`, `front_m`, `tail_m`, `u_tail`, `u_front`,
    /// `holdup_mean` per body). `steps`: Field takes `dt_s`, `dt_min_s`,
    /// `dt_max_s`, `max_holdup_change` (default 0.1) and `max_pressure_change`
    /// (default 0.05) per step; Flux takes `dt_s` alone; Wave's step is set by its
    /// CFL limit and it refuses `steps`.  `equipment` (Field only):
    /// `inlet_gas_volume` m3 of gas behind the inlet at its pressure; `well`,
    /// `{"type": "table", "points": \[{"pressure", "oil_rate", "gas_rate",
    /// "water_rate"}\]}` (MPa, kSm3/day; the highest pressure is where it stops;
    /// above it the reservoir takes fluid back along the last segment) or `{"type":
    /// "inflow_model", "inflow": <engine inflow input with its fluid>, "points":
    /// <default 60>}`, the inlet rates then following the inlet pressure and the
    /// boundary's rates ignored; `gas_lift`, `\[{"distance_from_inlet" m,
    /// "temperature" K, "valve": {"annulus_volume" m3, "port_area" m2, "cd"}}\]`
    /// supplied by `boundary.lift_gas_rate` (kSm3/day per point, schedulable), into
    /// the tubing or, with a valve, into the annulus, which passes it one way and
    /// chokes at a pressure ratio of 0.55; `separator`, `{"volume" m3, "gas":
    /// {"type": "held_pressure"} or {"type": "valve", "area" m2, "cd"},
    /// "level_set_point" (share), "drain_gain" 1/s}`, whose gas leaves against
    /// `outlet_pressure`. The run then returns `equipment`: inlet rates, lift gas,
    /// annulus pressures and the separator's pressure, level and outflows.  Every
    /// scheme works inside the pressure and temperature box its fluid was baked
    /// over: Wave clamps a cell to it, Flux refuses a step that would leave it and
    /// retries shorter (a step accepted at the shortest length is counted in
    /// `failed_steps`), and Field treats a state outside it as a failed step.
    /// Solver options other than `flow_model`, `steps`, `gas_transfer`, `closure`,
    /// `slug_capturing`, `slug_tracking` and `equipment` cannot be set. `solver` is
    /// set from the tool. Graphsolve-Field also takes a network (gathering and
    /// splitting, one outlet or several, `boundary.outlets`): `network_payload`
    /// with `network.branches` (each `{name, path}`), or bare `branches` (each
    /// `{name, segments, downstream, upstream}`) with `fluid`, and `sources` (each
    /// `{branch, oil_rate, water_rate, gas_rate, inlet_temperature, well}`).  The
    /// result is `stats` (cells, length_m, simulated_s, steps, ...) and
    /// `recording`: `geometry` of the recorded cells, `time_s`, `n_cells`, and
    /// `series` of `{variable, unit, values}` with `values\[sample * n_cells +
    /// cell\]`.
    pub transient_json: serde_json::Value,
}

/// Arguments for [`GraphSolve::run_transient_wave`](crate::GraphSolve::run_transient_wave).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RunTransientWaveParams {
    /// Transient request, as a JSON object or a JSON string. Pressure MPa, rates
    /// kSm3/day at standard conditions, temperature K, lengths m.  Pipe and fluid,
    /// in one of three forms: - Line: `fluids` (network fluid entries), a `source`
    /// node, a `line` of   edges listed INLET FIRST and a `sink` node, each block
    /// in the network   solver's schema. `source` is `{"node_type":
    /// "fixed_rate_source",   "source_sink_data": {...}}` (its `fixed_rate`, cuts
    /// or `phase_rates`   split as a network solve splits them;
    /// `inlet_temperature`) or a   `pressure_dependent_source` with `inflow`, an
    /// engine inflow model   (`"table"` with `ipr_table` taken point for point, the
    /// points'   temperatures unused; any other model tabulated). Each `line` edge
    /// is   `{"edge_type": "pipe", "pipe_data": {...}}`, its `pipe_geometry` from
    /// the edge's target end, with `injection` calculation points as   gas-lift
    /// points at their measured depth; a `choke` edge with   `choke_data` may close
    /// the line as the outlet choke. `sink` is a   `fixed_pressure_sink` whose
    /// `boundary_pressure` is the outlet   pressure. Field, Flux and Wave all take
    /// it, except that only Field   takes a well inflow or gas lift, and Flux needs
    /// a pressure outlet at   t = 0. - Network: `network_payload` (a model-format
    /// network: `format`,   `elements`, `fluids`, `sources`) and `path`:
    /// `{"select": "edges",   "edges": \[{"edge_id": "<id>"}, ...\]}`, the pipe
    /// edges of one route   listed INLET FIRST. They are joined in that order and
    /// not checked for   continuity; each keeps its drawn direction (`source`
    /// upstream) with   its `pipe_geometry` laid out as a network solve lays it,
    /// from the   `target` end to the `source` end, the inlet at the last listed
    /// segment (survey stations by measured depth). Only the geometry and   the
    /// fluid are read from the network: the fluid named by the first   edge's
    /// source node, or the only fluid. An annulus or a restriction   segment is
    /// refused. - Bare: `segments` listed OUTLET FIRST, and `fluid`, a network
    /// fluid   entry `{id, model_type, model}`. A segment has `pipe_length` m,
    /// `pipe_diameter` m and `pipe_angle` in degrees from vertical along the   flow
    /// (0 flowing up, 90 horizontal, 180 flowing down), and optionally
    /// `pipe_roughness` m (default 4.6e-5), `max_cell_length` m (this   segment
    /// only), and `surrounding_temperature` K with   `heat_transfer_coefficient`
    /// W/(m2 K) (both, for heat exchange).  Every fluid is baked once into a (P, T)
    /// table from the engine's own fluid model: a black-oil or table fluid's
    /// `fluid_type`, correlation choices, `pvt_table` and `salinity` are honoured
    /// (`reference_oil_density` and `reference_gas_mw` are required), an equation-
    /// of-state fluid's water takes `pvt.salinity_ppm`.  `flow_model` (optional):
    /// omitted, every scheme runs the TRICKLE three-phase structure; `trickle` runs
    /// TRICKLE with the water on its own velocity (Field: its own field and
    /// momentum row, and `oil_holdup`, `water_holdup`, `oil_velocity`,
    /// `water_velocity` returned); `goat` runs GOAT's two-fluid closure on one
    /// lumped liquid through the same structure; `tfs` Wave's two-fluid friction at
    /// the boundary rates with the drift-flux gas velocity (Wave only; Flux and
    /// Field refuse it).  `time`: `total` in `unit` (`seconds`, `minutes`, `hours`
    /// or `days`; default `hours`), and `record_interval_s`, the recording interval
    /// in seconds whatever the unit (default 30).  `boundary`, the state at t = 0:
    /// `outlet_pressure` MPa (for a choke, the pressure downstream of it); inlet
    /// `oil_rate`, `water_rate` and `gas_rate` kSm3/day, where `gas_rate` is the
    /// total gas, dissolved included, and an omitted rate is 0; `inlet_temperature`
    /// K; `water_salinity` ppm of the water entering; and `outlet`: `{"type":
    /// "pressure"}` (default), `{"type": "closed"}` or `{"type": "choke", "area":
    /// <m2>, "cd": <default 0.84>, "downstream_resistance": {"gas": <Pa per Sm3/s>,
    /// "liquid": <Pa per Sm3/s>}}` (the resistance optional, Field only: the choke
    /// then discharges against `outlet_pressure` plus the resistances times the
    /// free gas and the liquid through it, as a line to a separator does). In the
    /// network and bare forms `outlet_pressure`, `inlet_temperature` and a non-zero
    /// rate are required; nothing is taken from the network's nodes. In the line
    /// form the nodes give them: `boundary` then adds the outlet type,
    /// `water_salinity` and `lift_gas_rate`, and may give the pressure or
    /// temperature only where the nodes do not; a line's rates are always its
    /// source's. The run starts from the steady state of this boundary, and
    /// Graphsolve-Flux needs a `pressure` outlet at t = 0.  `schedule`: `\[{"at":
    /// <time in time.unit>, "set": {<boundary fields>}}\]`. Fields not set carry
    /// forward. Rates, `outlet_pressure`, choke `area` and `water_salinity` ramp
    /// linearly from the previous event (t = 0 counts as one), so a lone event at
    /// 0.5 h is a 30-minute ramp starting at t = 0; a `water_salinity` first given
    /// at a later event ramps from the fluid's own salinity. `inlet_temperature`,
    /// choke `cd` and the outlet `type` step at the event. For a step in a ramped
    /// value, add an event with an empty `set` at the same `at`, listed first. The
    /// outlet and the inlet rates are the only valve controls: close the outlet for
    /// a valve slam, set the rates to 0 for a shut-in. In the line form a `set`
    /// takes `source` (fields of `source_sink_data`, carried forward and split
    /// again) and `sink` (`boundary_pressure`) in place of rates and
    /// `outlet_pressure`.  `results`: `detail` is `summary` (default: pressure,
    /// gas_fraction and mixture_velocity at the outlet and inlet cells), `profiles`
    /// (the `variables` listed, default those three, at every `cell_stride`-th cell
    /// plus both ends, or at the `cells` listed by index from 0 at the outlet) or
    /// `full` (every variable the scheme carries, every cell; `variables`,
    /// `cell_stride` and `cells` are ignored). Variables: pressure, temperature,
    /// gas_fraction, liquid_holdup, gas_velocity, liquid_velocity,
    /// mixture_velocity, mixture_density, oil_fraction, salinity, solution_gor,
    /// sound_speed, oil_holdup, water_holdup, oil_velocity, water_velocity.
    /// Responses over about two million values are refused.  `discretisation`:
    /// `max_cell_length` m (default 50).  `pvt`: the table's `p_min_mpa`,
    /// `p_max_mpa`, `t_min_k` and `t_max_k` (inferred from the geometry and the t =
    /// 0 boundary when omitted; the schemes hold their states inside the box, so
    /// widen it for a run that may leave it), `pressure_nodes` (default 240),
    /// `temperature_nodes` (default 36) and, for an equation-of-state fluid,
    /// `salinity_ppm` of its water.  `gas_transfer`: how gas moves between solution
    /// and the free phase, `{"liberation": <rate>, "dissolution": <rate>}`, each
    /// `"none"`, `"instant"` or `{"time_constant_s": <s>}`. Omitted, gas comes out
    /// of solution at once and never dissolves again. Field and Flux take any
    /// setting (Field takes `instant` as a 1 s relaxation); Wave's is fixed at the
    /// default. Whatever is set, the steady state the run starts from holds the oil
    /// at saturation.  `closure` (every scheme; each field optional, its default
    /// the closure's own): `emulsion` (true: the emulsion viscosity for mixed
    /// liquids; false, the linear mix), `oil_water_slip` (true: drops of one liquid
    /// drift through the other), `inversion_water_cut` (the water cut at phase
    /// inversion, in place of the viscosity-ratio estimate), `oil_water_interface`
    /// (`faster_layer`, the default, or `wavy`: the oil-water interfacial law of
    /// stratified layers), `dispersed_cap` (default 1: an upper bound on the share
    /// of the dispersed liquid held as drops; less keeps the rest in a layer at its
    /// own velocity, a study of a liquid left behind), `noslip_froude` (default
    /// \[4, 18\]: the band of drift Froude number over which the slug unit tends to
    /// the no-slip mixture; raised, say \[40, 180\], the unit keeps its slip at
    /// speed and its film falls back as churn flow does, a study of a riser's
    /// liquid) and, Field and Flux, `zone_band` (default \[0.001, 0.05\]: the
    /// holdup band over which a liquid zone's momentum row blends from riding its
    /// carrier to its own force balance; a thin water layer rides the oil below its
    /// top), `regime_screens` (default false: skip the closures the transition
    /// criteria rule out), the kernel's numbers given beside them
    /// (`malnes_coefficient` 83, `bubble_c0` 1.2, `bubble_drift_coefficient` 0.35,
    /// `body_gas_drift_m_s` 0.2, `distributed_limit` \[1.5, 3\],
    /// `film_lift_angle_floor` 0.3, `annular_onset` \[1, 1.5\],
    /// `taylor_film_friction` 0.005, `dense_gas_film_friction` 30,
    /// `entrainment_cap` 0.35, `wave_friction` {coefficient 15, onset_velocity_m_s
    /// 5, density_cap 4}, `kh_band` \[0.8, 1.25\]), Flux's `deposition_coefficient`
    /// (2.3e-4) and Field's `drop_relaxation_transits` (1). None of these is a
    /// calibrated setting: omitted, every scheme runs the closure as calibrated,
    /// and a value out of range or on the wrong scheme is refused by name.
    /// `slug_capturing`: true (Field only, default false) runs the closure's
    /// separated flow alone, so slugs form on the grid as cells that fill with
    /// liquid; it needs cells of the order of the pipe diameter. `slug_tracking`
    /// (Field only, a single line, default off): `{}` or `{"train_unit_length_m":
    /// 300, "max_body_holdup": 0.9, "min_birth_cells": 3, "site_window_m": 1000,
    /// "birth_setback_m": 200, "wake_amplitude": 8, "wake_decay": 1.06,
    /// "min_length_d": 1, "length_spread": 0.5, "seed_level_cos": 0.3, "seed": 1}`
    /// tracks slug bodies as objects on a coarse grid (cells of tens of diameters):
    /// where the closure holds a slug unit the grid carries the separated flow and
    /// the bodies ride on it, born at the unit's onset, laid along the line at the
    /// start one per `train_unit_length_m`, released to the grid's own closure
    /// where the closure holds no unit (a riser). It costs several times a plain
    /// run; the response adds `tracked_slugs`: `events` (born, merged, died, left,
    /// released, each with `t_s`, `id`, `x_m` from the outlet and `length_m`) and
    /// `snapshots` at each record (`id`, `front_m`, `tail_m`, `u_tail`, `u_front`,
    /// `holdup_mean` per body). `steps`: Field takes `dt_s`, `dt_min_s`,
    /// `dt_max_s`, `max_holdup_change` (default 0.1) and `max_pressure_change`
    /// (default 0.05) per step; Flux takes `dt_s` alone; Wave's step is set by its
    /// CFL limit and it refuses `steps`.  `equipment` (Field only):
    /// `inlet_gas_volume` m3 of gas behind the inlet at its pressure; `well`,
    /// `{"type": "table", "points": \[{"pressure", "oil_rate", "gas_rate",
    /// "water_rate"}\]}` (MPa, kSm3/day; the highest pressure is where it stops;
    /// above it the reservoir takes fluid back along the last segment) or `{"type":
    /// "inflow_model", "inflow": <engine inflow input with its fluid>, "points":
    /// <default 60>}`, the inlet rates then following the inlet pressure and the
    /// boundary's rates ignored; `gas_lift`, `\[{"distance_from_inlet" m,
    /// "temperature" K, "valve": {"annulus_volume" m3, "port_area" m2, "cd"}}\]`
    /// supplied by `boundary.lift_gas_rate` (kSm3/day per point, schedulable), into
    /// the tubing or, with a valve, into the annulus, which passes it one way and
    /// chokes at a pressure ratio of 0.55; `separator`, `{"volume" m3, "gas":
    /// {"type": "held_pressure"} or {"type": "valve", "area" m2, "cd"},
    /// "level_set_point" (share), "drain_gain" 1/s}`, whose gas leaves against
    /// `outlet_pressure`. The run then returns `equipment`: inlet rates, lift gas,
    /// annulus pressures and the separator's pressure, level and outflows.  Every
    /// scheme works inside the pressure and temperature box its fluid was baked
    /// over: Wave clamps a cell to it, Flux refuses a step that would leave it and
    /// retries shorter (a step accepted at the shortest length is counted in
    /// `failed_steps`), and Field treats a state outside it as a failed step.
    /// Solver options other than `flow_model`, `steps`, `gas_transfer`, `closure`,
    /// `slug_capturing`, `slug_tracking` and `equipment` cannot be set. `solver` is
    /// set from the tool. Graphsolve-Field also takes a network (gathering and
    /// splitting, one outlet or several, `boundary.outlets`): `network_payload`
    /// with `network.branches` (each `{name, path}`), or bare `branches` (each
    /// `{name, segments, downstream, upstream}`) with `fluid`, and `sources` (each
    /// `{branch, oil_rate, water_rate, gas_rate, inlet_temperature, well}`).  The
    /// result is `stats` (cells, length_m, simulated_s, steps, ...) and
    /// `recording`: `geometry` of the recorded cells, `time_s`, `n_cells`, and
    /// `series` of `{variable, unit, values}` with `values\[sample * n_cells +
    /// cell\]`.
    pub transient_json: serde_json::Value,
}

/// Arguments for [`GraphSolve::screen_asphaltene_risk`](crate::GraphSolve::screen_asphaltene_risk).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ScreenAsphalteneRiskParams {
    /// Bubble-point pressure in MPa
    pub bubble_point_pressure: f64,
    /// Live-oil density at the reservoir state \[kg/m3\]
    pub live_oil_density: f64,
    /// Reservoir (or local) pressure in MPa
    pub reservoir_pressure: f64,
}

/// Arguments for [`GraphSolve::screen_hydrate_risk`](crate::GraphSolve::screen_hydrate_risk).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ScreenHydrateRiskParams {
    /// Local pressure in MPa
    pub pressure: f64,
    /// Local operating temperature in K
    pub temperature: f64,
    /// Component names. Required by the vdWP models — a specific gravity carries no
    /// cavity-occupancy information.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub component_names: Option<Vec<String>>,
    /// Thermodynamic inhibitor
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inhibitor: Option<InhibitorName>,
    /// Inhibitor mass fraction in the WATER phase \[wt %\], not in the bulk stream
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inhibitor_wt_pct: Option<f64>,
    /// Hydrate thermodynamics (default vdwp_combined)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<HydrateModelName>,
    /// Vapour mole fractions, aligned with component_names
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mole_fractions: Option<Vec<f64>>,
    /// Component molecular weights \[g/mol\], to derive a specific gravity for
    /// towler_mokhatab
    #[serde(skip_serializing_if = "Option::is_none")]
    pub molecular_weights: Option<Vec<f64>>,
    /// Gas specific gravity (air = 1). towler_mokhatab only; derived from the
    /// composition when omitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub specific_gravity: Option<f64>,
}

/// Arguments for [`GraphSolve::screen_liquid_loading`](crate::GraphSolve::screen_liquid_loading).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ScreenLiquidLoadingParams {
    /// Gas density \[kg/m3\]
    pub gas_density: f64,
    /// Actual superficial gas velocity \[m/s\]
    pub gas_velocity: f64,
    /// Liquid density \[kg/m3\]
    pub liquid_density: f64,
    /// Gas-liquid surface tension \[N/m\]
    pub surface_tension: f64,
}

/// Arguments for [`GraphSolve::screen_scale_risk`](crate::GraphSolve::screen_scale_risk).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ScreenScaleRiskParams {
    /// Local total pressure in MPa
    pub pressure: f64,
    /// Local temperature in K
    pub temperature: f64,
    /// Produced-water ion analysis in mg/l
    pub water_analysis: serde_json::Value,
    /// CO2 fugacity \[bar\]. Supply this or co2_mole_fraction. The earlier name
    /// co2_fugacity is still accepted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub co2_fugacity_bar: Option<f64>,
    /// CO2 mole fraction in the gas phase, converted to a fugacity through the
    /// NORSOK fugacity coefficient at the given pressure and temperature.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub co2_mole_fraction: Option<f64>,
    /// H2S fugacity \[bar\]. Supply this or h2s_mole_fraction. The earlier name
    /// h2s_fugacity is still accepted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub h2s_fugacity_bar: Option<f64>,
    /// H2S mole fraction in the gas phase, converted to a partial pressure.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub h2s_mole_fraction: Option<f64>,
    /// Restrict the screen to these minerals. Omit for all eight.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minerals: Option<Vec<ScaleMineralName>>,
    /// Measured in-situ pH. Bypasses the charge-balance solve.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ph: Option<f64>,
    /// Produced-water mass rate \[kg/s\], to report scale as a mass rate
    #[serde(skip_serializing_if = "Option::is_none")]
    pub water_mass_rate: Option<f64>,
}

/// Arguments for [`GraphSolve::screen_wax_risk`](crate::GraphSolve::screen_wax_risk).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ScreenWaxRiskParams {
    /// Local operating temperature in K
    pub temperature: f64,
    /// Activity model - sle model (default regular_solution)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activity_model: Option<WaxActivityModelName>,
    /// Component names, aligned with mole_fractions - won and sle models. When
    /// wax_former_mask is omitted, a name that resolves to a normal paraffin
    /// (n-hexadecane, n-C24, ...) is a wax former if it is n-C16 or heavier; any
    /// other name falls back to the molecular-weight threshold. The sle result also
    /// names its dominant wax former from this list.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub component_names: Option<Vec<String>>,
    /// C7+ density \[kg/m3\] - screening model
    #[serde(skip_serializing_if = "Option::is_none")]
    pub density_c7_plus: Option<f64>,
    /// Measured enthalpies of fusion \[J/mol\] per component - won and sle models.
    /// Nulls fall back to the Won correlation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enthalpies_of_fusion: Option<Vec<f64>>,
    /// Solid-solid transition enthalpies \[J/mol\] per component - sle model
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enthalpies_of_transition: Option<Vec<f64>>,
    /// Apply the heat-capacity-of-fusion correction - sle model (default true).
    /// Uses heat_capacity_of_fusion_j_per_mol_k where given, else the Pedersen
    /// correlation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub heat_capacity_correction: Option<bool>,
    /// Heat capacity of fusion, Cp(liquid) - Cp(solid) \[J/(mol K)\], per
    /// component - sle model, applied when heat_capacity_correction is on. Nulls fall back to
    /// the Pedersen correlation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub heat_capacity_of_fusion_j_per_mol_k: Option<Vec<f64>>,
    /// Liquid molar volumes \[cm3/mol\] per component - sle model activity
    /// coefficients. Nulls fall back to the Won paraffin-density correlation, or a
    /// light-hydrocarbon fit below 70 g/mol.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub liquid_molar_volume_cm3_per_mol: Option<Vec<f64>>,
    /// Liquid solubility parameters \[MPa^0.5\] per component - sle model activity
    /// coefficients. Nulls fall back to a correlation in molar mass.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub liquid_solubility_parameter_mpa_half: Option<Vec<f64>>,
    /// Measured melting points \[K\] per component - won and sle models. Nulls fall
    /// back to the Won correlation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub melting_points: Option<Vec<f64>>,
    /// Wax model (default screening)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<WaxModelName>,
    /// Component mole fractions - won and sle models
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mole_fractions: Option<Vec<f64>>,
    /// Component molecular weights \[g/mol\] - won and sle models
    #[serde(skip_serializing_if = "Option::is_none")]
    pub molecular_weights: Option<Vec<f64>>,
    /// C7+ molecular weight \[g/mol\] - screening model
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mw_c7_plus: Option<f64>,
    /// Paraffin mass fraction of the C7+ cut - screening model
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paraffin_mass_fraction: Option<f64>,
    /// Solid-to-liquid molar volume ratio - sle model (default 1: the solid and
    /// liquid molar volumes are taken as equal). Must be positive.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub solid_molar_volume_ratio: Option<f64>,
    /// Solid-solid (rotator-phase) transition temperatures \[K\] per component -
    /// sle model
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transition_temperatures: Option<Vec<f64>>,
    /// Watson K, used to estimate the paraffin fraction when it is not supplied -
    /// screening model
    #[serde(skip_serializing_if = "Option::is_none")]
    pub watson_k: Option<f64>,
    /// Which components are wax formers - won and sle models. Omit to identify them
    /// from component_names, or without names from a molecular-weight threshold of
    /// about n-C16 (226.45 g/mol).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wax_former_mask: Option<Vec<bool>>,
}

/// Arguments for [`GraphSolve::solve_network`](crate::GraphSolve::solve_network).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SolveNetworkParams {
    /// Complete network definition in the model format. Accepts the object
    /// directly, or the same payload as a JSON string.  The elements of a saved
    /// model as they are stored: `elements\[\]` of `{group, data}` with string ids
    /// (or `tabs\[\]` of `{id, elements}` with a `tab_id` naming the tab to solve),
    /// `node_type` by name (`fixed_rate_source`, `fixed_pressure_source`,
    /// `pressure_dependent_source`, `network_node`, `fixed_pressure_sink`,
    /// `fixed_rate_sink`), `edge_type` by name (`no_pressure_loss`, `pipe`,
    /// `choke`, `heat_exchanger`, `compressor`, `pump`, `turbine`, `jt_valve`,
    /// `heater_cooler`, `reactor`), edges joined by `source`/`target` element ids,
    /// with the `fluids`, `sources` and `process_equipment` libraries at the top
    /// level and optional `solver_profile` (one of the app's solver profiles, as
    /// stored), `solve_parameters` (laid over the profile key by key) and
    /// `chemical_treatment` blocks. A model exported from the app is accepted as it
    /// is, solving with the profile its tab names. The reply carries `results` on
    /// each element.
    pub network_json: serde_json::Value,
}

/// Arguments for [`GraphSolve::solve_network_map`](crate::GraphSolve::solve_network_map).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SolveNetworkMapParams {
    /// Network payload accepted by `solve_network` (object or JSON string).
    /// Measurements are `{value, variance}`, and a tight (small) variance means a
    /// trusted instrument. A pressure gauge is `fixed_pressure` on a `network_node`
    /// \[MPa, MPa^2\]; it is read on no other node type, so the boundary pressures
    /// of sources and sinks stay hard. A rate meter is `measured_rate` on an edge
    /// (`total_mass` flow model, all phases summed) or `measured_phase_rates` with
    /// any of `oil`, `water`, `gas`, `injection_gas` (`multiphase` flow model, set
    /// by `solve_parameters.flow_model`), in kSm^3/day at standard conditions with
    /// variance \[(kSm^3/day)^2\]. A mass meter is `measured_mass_rate` on an edge
    /// (either flow model), in kg/s with variance \[(kg/s)^2\]: the total over
    /// every stream on the edge, lift gas and water included. A venturi's dP
    /// transmitter is `measured_throat_dp` on a `venturi` choke edge, inlet minus
    /// throat \[MPa, MPa^2\]. Source inputs given a variance in
    /// `source_sink_data.beliefs` (`multiphase` only), and a pump's wear factors
    /// given one in `pump_data.centrifugal.beliefs` (`head_factor`,
    /// `efficiency_factor`; black-oil flow models), are estimated from the
    /// measurements. Include a `map_config` inside `solve_parameters`, or a
    /// `solver_profile` whose `solver_mode` is `map`, to tune `physics_variance`
    /// and the lambda schedule; if omitted, MAP mode is still enabled with engine
    /// defaults.
    pub network_json: serde_json::Value,
}

/// Arguments for [`GraphSolve::split_plus_fraction`](crate::GraphSolve::split_plus_fraction).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SplitPlusFractionParams {
    /// Split configuration as a JSON object (or string): the `composition` (full,
    /// or `{ "component_names": \[...\] }` where a plus fraction is `{ "name",
    /// "molecular_weight", "specific_gravity" }`), `overall_mole_fractions`,
    /// `heavy_index`, `number_of_pseudo_components`, and optional gamma-
    /// distribution parameters (`alpha`, `eta`, `highest_mw`).
    pub split_json: serde_json::Value,
}

/// Arguments for [`GraphSolve::transient_bhp_history`](crate::GraphSolve::transient_bhp_history).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct TransientBhpHistoryParams {
    /// The inflow model (see `generate_ipr_curve` for the fields each `ipr_model`
    /// needs) plus the data the tool consumes: - matching: `test_points`, at least
    /// 2 observed points, each   `{oil_rate, gas_rate, water_rate, pressure,
    /// temperature}` with rates   in kSm³/day at standard conditions, `pressure`
    /// the measured flowing   bottom-hole pressure \[MPa\] and `temperature` \[K\].
    /// All five are   required (0 for an absent phase). The fit reads `oil_rate`
    /// for the   oil models and `gas_rate` for `forchheimer_ab`. The coefficient
    /// being   fitted need not be supplied. - `transient_bhp_history`:
    /// `rate_history`, steps `{time_hours, rate}`   with the rate in kSm³/day of
    /// the fluid's primary phase. - `transient_rate_history`: `pressure_history`,
    /// steps `{time_hours,   pressure \[MPa\]}`. - `rta_diagnostics`:
    /// `rta_history`, samples `{time_hours, rate   \[kSm³/day\], pressure
    /// \[MPa\]}`.  The three history tools need a transient `ipr_model`.
    pub inflow_model: serde_json::Value,
}

/// Arguments for [`GraphSolve::transient_rate_history`](crate::GraphSolve::transient_rate_history).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct TransientRateHistoryParams {
    /// The inflow model (see `generate_ipr_curve` for the fields each `ipr_model`
    /// needs) plus the data the tool consumes: - matching: `test_points`, at least
    /// 2 observed points, each   `{oil_rate, gas_rate, water_rate, pressure,
    /// temperature}` with rates   in kSm³/day at standard conditions, `pressure`
    /// the measured flowing   bottom-hole pressure \[MPa\] and `temperature` \[K\].
    /// All five are   required (0 for an absent phase). The fit reads `oil_rate`
    /// for the   oil models and `gas_rate` for `forchheimer_ab`. The coefficient
    /// being   fitted need not be supplied. - `transient_bhp_history`:
    /// `rate_history`, steps `{time_hours, rate}`   with the rate in kSm³/day of
    /// the fluid's primary phase. - `transient_rate_history`: `pressure_history`,
    /// steps `{time_hours,   pressure \[MPa\]}`. - `rta_diagnostics`:
    /// `rta_history`, samples `{time_hours, rate   \[kSm³/day\], pressure
    /// \[MPa\]}`.  The three history tools need a transient `ipr_model`.
    pub inflow_model: serde_json::Value,
}

/// Arguments for [`GraphSolve::trickle_detail`](crate::GraphSolve::trickle_detail).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct TrickleDetailParams {
    /// Pipe angle from vertical in degrees, in the flow direction (0=vertical
    /// upflow, 90=horizontal, 180=vertical downflow)
    pub angle: f64,
    /// Densities \[gas, oil, water\] in kg/m3
    pub density: Vec<f64>,
    /// Pipe diameter in meters
    pub diameter: f64,
    /// Gas-oil interfacial tension in N/m (`iftog` of calculate_fluid_properties);
    /// the gas-liquid tension itself when `ift_gas_water` is not given
    pub ift: f64,
    /// Pressure in MPa
    pub pressure: f64,
    /// Absolute pipe roughness in meters
    pub roughness: f64,
    /// Superficial velocities \[gas, oil, water\] in m/s
    pub velocity: Vec<f64>,
    /// Viscosities \[gas, oil, water\] in Pa.s
    pub viscosity: Vec<f64>,
    /// Imposed states at which to evaluate the forces, as a transient scheme does.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub evaluate_at: Option<Vec<serde_json::Value>>,
    /// Gas-water interfacial tension in N/m (`iftgw`). Given, the gas-liquid
    /// tension TRICKLE reads is `ift` and this weighted by the water share of the
    /// liquid's superficial velocity, as the transient solvers form it; omitted, it
    /// is `ift`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ift_gas_water: Option<f64>,
    /// Oil-water interfacial tension in N/m (`iftow`; default `ift`)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ift_oil_water: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options: Option<serde_json::Value>,
    /// Scan v_SG at the point's liquid rates for the onsets and the gradient's
    /// slopes (default true; a few hundred structure solves, milliseconds).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scan: Option<bool>,
}

/// Arguments for [`GraphSolve::tune_mpfm_allocation`](crate::GraphSolve::tune_mpfm_allocation).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct TuneMpfmAllocationParams {
    /// MPFM tuning configuration as a JSON object (or string): one or more
    /// observation rows (measured vs reference) plus the parameters and bounds to
    /// fit. The inverse of `calculate_mpfm_allocation`.
    pub tuning_json: serde_json::Value,
}

/// Arguments for [`GraphSolve::validate_solver_payload`](crate::GraphSolve::validate_solver_payload).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ValidateSolverPayloadParams {
    /// Same network payload accepted by `solve_network` (object or JSON string).
    pub network_json: serde_json::Value,
}

/// Arguments for [`GraphSolve::welltest_deconvolve`](crate::GraphSolve::welltest_deconvolve).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WelltestDeconvolveParams {
    /// The operation's request, as a JSON object or a JSON string. Pressure MPa,
    /// time hours from the start of the rate history, surface rates kSm³/day,
    /// permeability mD, lengths m, viscosity Pa·s, compressibility 1/MPa, wellbore
    /// storage m³/MPa.  `welltest_simulate` takes `{problem, t}`;
    /// `welltest_diagnose` takes `{well, reservoir, fluid, rates, pressure, event,
    /// options?}`; `welltest_fit` takes `{problem, pressure, event, options?,
    /// fit?}`. A `problem` is `{well: {wellbore_radius}, reservoir: {thickness,
    /// porosity, total_compressibility}, fluid: {viscosity,
    /// formation_volume_factor}, rates: \[{t_start, q}\], model: {reservoir, well,
    /// boundary, wellbore}, boundary_options?, params: {name: {value, bounds?,
    /// scale?, fixed?, prior?}}}` with parameter names `k`, `skin`, `pi`, `c`, `d`,
    /// `d1`, `d2`, `re`, `omega`, `lambda`; a parameter without bounds is fixed.
    /// `pressure` is `{t: \[hours\], p: \[MPa\]}`, `event` is `{t0, t_end?}` with
    /// `t0` the start of the analysed rate period.
    pub request_json: serde_json::Value,
}

/// Arguments for [`GraphSolve::welltest_detect`](crate::GraphSolve::welltest_detect).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WelltestDetectParams {
    /// The operation's request, as a JSON object or a JSON string. Pressure MPa,
    /// time hours from the start of the rate history, surface rates kSm³/day,
    /// permeability mD, lengths m, viscosity Pa·s, compressibility 1/MPa, wellbore
    /// storage m³/MPa.  `welltest_simulate` takes `{problem, t}`;
    /// `welltest_diagnose` takes `{well, reservoir, fluid, rates, pressure, event,
    /// options?}`; `welltest_fit` takes `{problem, pressure, event, options?,
    /// fit?}`. A `problem` is `{well: {wellbore_radius}, reservoir: {thickness,
    /// porosity, total_compressibility}, fluid: {viscosity,
    /// formation_volume_factor}, rates: \[{t_start, q}\], model: {reservoir, well,
    /// boundary, wellbore}, boundary_options?, params: {name: {value, bounds?,
    /// scale?, fixed?, prior?}}}` with parameter names `k`, `skin`, `pi`, `c`, `d`,
    /// `d1`, `d2`, `re`, `omega`, `lambda`; a parameter without bounds is fixed.
    /// `pressure` is `{t: \[hours\], p: \[MPa\]}`, `event` is `{t0, t_end?}` with
    /// `t0` the start of the analysed rate period.
    pub request_json: serde_json::Value,
}

/// Arguments for [`GraphSolve::welltest_diagnose`](crate::GraphSolve::welltest_diagnose).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WelltestDiagnoseParams {
    /// The operation's request, as a JSON object or a JSON string. Pressure MPa,
    /// time hours from the start of the rate history, surface rates kSm³/day,
    /// permeability mD, lengths m, viscosity Pa·s, compressibility 1/MPa, wellbore
    /// storage m³/MPa.  `welltest_simulate` takes `{problem, t}`;
    /// `welltest_diagnose` takes `{well, reservoir, fluid, rates, pressure, event,
    /// options?}`; `welltest_fit` takes `{problem, pressure, event, options?,
    /// fit?}`. A `problem` is `{well: {wellbore_radius}, reservoir: {thickness,
    /// porosity, total_compressibility}, fluid: {viscosity,
    /// formation_volume_factor}, rates: \[{t_start, q}\], model: {reservoir, well,
    /// boundary, wellbore}, boundary_options?, params: {name: {value, bounds?,
    /// scale?, fixed?, prior?}}}` with parameter names `k`, `skin`, `pi`, `c`, `d`,
    /// `d1`, `d2`, `re`, `omega`, `lambda`; a parameter without bounds is fixed.
    /// `pressure` is `{t: \[hours\], p: \[MPa\]}`, `event` is `{t0, t_end?}` with
    /// `t0` the start of the analysed rate period.
    pub request_json: serde_json::Value,
}

/// Arguments for [`GraphSolve::welltest_fit`](crate::GraphSolve::welltest_fit).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WelltestFitParams {
    /// The operation's request, as a JSON object or a JSON string. Pressure MPa,
    /// time hours from the start of the rate history, surface rates kSm³/day,
    /// permeability mD, lengths m, viscosity Pa·s, compressibility 1/MPa, wellbore
    /// storage m³/MPa.  `welltest_simulate` takes `{problem, t}`;
    /// `welltest_diagnose` takes `{well, reservoir, fluid, rates, pressure, event,
    /// options?}`; `welltest_fit` takes `{problem, pressure, event, options?,
    /// fit?}`. A `problem` is `{well: {wellbore_radius}, reservoir: {thickness,
    /// porosity, total_compressibility}, fluid: {viscosity,
    /// formation_volume_factor}, rates: \[{t_start, q}\], model: {reservoir, well,
    /// boundary, wellbore}, boundary_options?, params: {name: {value, bounds?,
    /// scale?, fixed?, prior?}}}` with parameter names `k`, `skin`, `pi`, `c`, `d`,
    /// `d1`, `d2`, `re`, `omega`, `lambda`; a parameter without bounds is fixed.
    /// `pressure` is `{t: \[hours\], p: \[MPa\]}`, `event` is `{t0, t_end?}` with
    /// `t0` the start of the analysed rate period.
    pub request_json: serde_json::Value,
}

/// Arguments for [`GraphSolve::welltest_qc`](crate::GraphSolve::welltest_qc).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WelltestQcParams {
    /// The operation's request, as a JSON object or a JSON string. Pressure MPa,
    /// time hours from the start of the rate history, surface rates kSm³/day,
    /// permeability mD, lengths m, viscosity Pa·s, compressibility 1/MPa, wellbore
    /// storage m³/MPa.  `welltest_simulate` takes `{problem, t}`;
    /// `welltest_diagnose` takes `{well, reservoir, fluid, rates, pressure, event,
    /// options?}`; `welltest_fit` takes `{problem, pressure, event, options?,
    /// fit?}`. A `problem` is `{well: {wellbore_radius}, reservoir: {thickness,
    /// porosity, total_compressibility}, fluid: {viscosity,
    /// formation_volume_factor}, rates: \[{t_start, q}\], model: {reservoir, well,
    /// boundary, wellbore}, boundary_options?, params: {name: {value, bounds?,
    /// scale?, fixed?, prior?}}}` with parameter names `k`, `skin`, `pi`, `c`, `d`,
    /// `d1`, `d2`, `re`, `omega`, `lambda`; a parameter without bounds is fixed.
    /// `pressure` is `{t: \[hours\], p: \[MPa\]}`, `event` is `{t0, t_end?}` with
    /// `t0` the start of the analysed rate period.
    pub request_json: serde_json::Value,
}

/// Arguments for [`GraphSolve::welltest_rta_diagnose`](crate::GraphSolve::welltest_rta_diagnose).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WelltestRtaDiagnoseParams {
    /// The operation's request, as a JSON object or a JSON string. Pressure MPa,
    /// time hours from the start of the rate history, surface rates kSm³/day,
    /// permeability mD, lengths m, viscosity Pa·s, compressibility 1/MPa, wellbore
    /// storage m³/MPa.  `welltest_simulate` takes `{problem, t}`;
    /// `welltest_diagnose` takes `{well, reservoir, fluid, rates, pressure, event,
    /// options?}`; `welltest_fit` takes `{problem, pressure, event, options?,
    /// fit?}`. A `problem` is `{well: {wellbore_radius}, reservoir: {thickness,
    /// porosity, total_compressibility}, fluid: {viscosity,
    /// formation_volume_factor}, rates: \[{t_start, q}\], model: {reservoir, well,
    /// boundary, wellbore}, boundary_options?, params: {name: {value, bounds?,
    /// scale?, fixed?, prior?}}}` with parameter names `k`, `skin`, `pi`, `c`, `d`,
    /// `d1`, `d2`, `re`, `omega`, `lambda`; a parameter without bounds is fixed.
    /// `pressure` is `{t: \[hours\], p: \[MPa\]}`, `event` is `{t0, t_end?}` with
    /// `t0` the start of the analysed rate period.
    pub request_json: serde_json::Value,
}

/// Arguments for [`GraphSolve::welltest_rta_fit`](crate::GraphSolve::welltest_rta_fit).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WelltestRtaFitParams {
    /// The operation's request, as a JSON object or a JSON string. Pressure MPa,
    /// time hours from the start of the rate history, surface rates kSm³/day,
    /// permeability mD, lengths m, viscosity Pa·s, compressibility 1/MPa, wellbore
    /// storage m³/MPa.  `welltest_simulate` takes `{problem, t}`;
    /// `welltest_diagnose` takes `{well, reservoir, fluid, rates, pressure, event,
    /// options?}`; `welltest_fit` takes `{problem, pressure, event, options?,
    /// fit?}`. A `problem` is `{well: {wellbore_radius}, reservoir: {thickness,
    /// porosity, total_compressibility}, fluid: {viscosity,
    /// formation_volume_factor}, rates: \[{t_start, q}\], model: {reservoir, well,
    /// boundary, wellbore}, boundary_options?, params: {name: {value, bounds?,
    /// scale?, fixed?, prior?}}}` with parameter names `k`, `skin`, `pi`, `c`, `d`,
    /// `d1`, `d2`, `re`, `omega`, `lambda`; a parameter without bounds is fixed.
    /// `pressure` is `{t: \[hours\], p: \[MPa\]}`, `event` is `{t0, t_end?}` with
    /// `t0` the start of the analysed rate period.
    pub request_json: serde_json::Value,
}

/// Arguments for [`GraphSolve::welltest_rta_forecast`](crate::GraphSolve::welltest_rta_forecast).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WelltestRtaForecastParams {
    /// The operation's request, as a JSON object or a JSON string. Pressure MPa,
    /// time hours from the start of the rate history, surface rates kSm³/day,
    /// permeability mD, lengths m, viscosity Pa·s, compressibility 1/MPa, wellbore
    /// storage m³/MPa.  `welltest_simulate` takes `{problem, t}`;
    /// `welltest_diagnose` takes `{well, reservoir, fluid, rates, pressure, event,
    /// options?}`; `welltest_fit` takes `{problem, pressure, event, options?,
    /// fit?}`. A `problem` is `{well: {wellbore_radius}, reservoir: {thickness,
    /// porosity, total_compressibility}, fluid: {viscosity,
    /// formation_volume_factor}, rates: \[{t_start, q}\], model: {reservoir, well,
    /// boundary, wellbore}, boundary_options?, params: {name: {value, bounds?,
    /// scale?, fixed?, prior?}}}` with parameter names `k`, `skin`, `pi`, `c`, `d`,
    /// `d1`, `d2`, `re`, `omega`, `lambda`; a parameter without bounds is fixed.
    /// `pressure` is `{t: \[hours\], p: \[MPa\]}`, `event` is `{t0, t_end?}` with
    /// `t0` the start of the analysed rate period.
    pub request_json: serde_json::Value,
}

/// Arguments for [`GraphSolve::welltest_simulate`](crate::GraphSolve::welltest_simulate).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WelltestSimulateParams {
    /// The operation's request, as a JSON object or a JSON string. Pressure MPa,
    /// time hours from the start of the rate history, surface rates kSm³/day,
    /// permeability mD, lengths m, viscosity Pa·s, compressibility 1/MPa, wellbore
    /// storage m³/MPa.  `welltest_simulate` takes `{problem, t}`;
    /// `welltest_diagnose` takes `{well, reservoir, fluid, rates, pressure, event,
    /// options?}`; `welltest_fit` takes `{problem, pressure, event, options?,
    /// fit?}`. A `problem` is `{well: {wellbore_radius}, reservoir: {thickness,
    /// porosity, total_compressibility}, fluid: {viscosity,
    /// formation_volume_factor}, rates: \[{t_start, q}\], model: {reservoir, well,
    /// boundary, wellbore}, boundary_options?, params: {name: {value, bounds?,
    /// scale?, fixed?, prior?}}}` with parameter names `k`, `skin`, `pi`, `c`, `d`,
    /// `d1`, `d2`, `re`, `omega`, `lambda`; a parameter without bounds is fixed.
    /// `pressure` is `{t: \[hours\], p: \[MPa\]}`, `event` is `{t0, t_end?}` with
    /// `t0` the start of the analysed rate period.
    pub request_json: serde_json::Value,
}

/// Arguments for [`GraphSolve::welltest_static_pressure`](crate::GraphSolve::welltest_static_pressure).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WelltestStaticPressureParams {
    /// The operation's request, as a JSON object or a JSON string. Pressure MPa,
    /// time hours from the start of the rate history, surface rates kSm³/day,
    /// permeability mD, lengths m, viscosity Pa·s, compressibility 1/MPa, wellbore
    /// storage m³/MPa.  `welltest_simulate` takes `{problem, t}`;
    /// `welltest_diagnose` takes `{well, reservoir, fluid, rates, pressure, event,
    /// options?}`; `welltest_fit` takes `{problem, pressure, event, options?,
    /// fit?}`. A `problem` is `{well: {wellbore_radius}, reservoir: {thickness,
    /// porosity, total_compressibility}, fluid: {viscosity,
    /// formation_volume_factor}, rates: \[{t_start, q}\], model: {reservoir, well,
    /// boundary, wellbore}, boundary_options?, params: {name: {value, bounds?,
    /// scale?, fixed?, prior?}}}` with parameter names `k`, `skin`, `pi`, `c`, `d`,
    /// `d1`, `d2`, `re`, `omega`, `lambda`; a parameter without bounds is fixed.
    /// `pressure` is `{t: \[hours\], p: \[MPa\]}`, `event` is `{t0, t_end?}` with
    /// `t0` the start of the analysed rate period.
    pub request_json: serde_json::Value,
}

/// Arguments for [`GraphSolve::welltest_surveillance_review`](crate::GraphSolve::welltest_surveillance_review).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WelltestSurveillanceReviewParams {
    /// The operation's request, as a JSON object or a JSON string. Pressure MPa,
    /// time hours from the start of the rate history, surface rates kSm³/day,
    /// permeability mD, lengths m, viscosity Pa·s, compressibility 1/MPa, wellbore
    /// storage m³/MPa.  `welltest_simulate` takes `{problem, t}`;
    /// `welltest_diagnose` takes `{well, reservoir, fluid, rates, pressure, event,
    /// options?}`; `welltest_fit` takes `{problem, pressure, event, options?,
    /// fit?}`. A `problem` is `{well: {wellbore_radius}, reservoir: {thickness,
    /// porosity, total_compressibility}, fluid: {viscosity,
    /// formation_volume_factor}, rates: \[{t_start, q}\], model: {reservoir, well,
    /// boundary, wellbore}, boundary_options?, params: {name: {value, bounds?,
    /// scale?, fixed?, prior?}}}` with parameter names `k`, `skin`, `pi`, `c`, `d`,
    /// `d1`, `d2`, `re`, `omega`, `lambda`; a parameter without bounds is fixed.
    /// `pressure` is `{t: \[hours\], p: \[MPa\]}`, `event` is `{t0, t_end?}` with
    /// `t0` the start of the analysed rate period.
    pub request_json: serde_json::Value,
}

/// Arguments for [`GraphSolve::welltest_surveillance_step`](crate::GraphSolve::welltest_surveillance_step).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WelltestSurveillanceStepParams {
    /// The operation's request, as a JSON object or a JSON string. Pressure MPa,
    /// time hours from the start of the rate history, surface rates kSm³/day,
    /// permeability mD, lengths m, viscosity Pa·s, compressibility 1/MPa, wellbore
    /// storage m³/MPa.  `welltest_simulate` takes `{problem, t}`;
    /// `welltest_diagnose` takes `{well, reservoir, fluid, rates, pressure, event,
    /// options?}`; `welltest_fit` takes `{problem, pressure, event, options?,
    /// fit?}`. A `problem` is `{well: {wellbore_radius}, reservoir: {thickness,
    /// porosity, total_compressibility}, fluid: {viscosity,
    /// formation_volume_factor}, rates: \[{t_start, q}\], model: {reservoir, well,
    /// boundary, wellbore}, boundary_options?, params: {name: {value, bounds?,
    /// scale?, fixed?, prior?}}}` with parameter names `k`, `skin`, `pi`, `c`, `d`,
    /// `d1`, `d2`, `re`, `omega`, `lambda`; a parameter without bounds is fixed.
    /// `pressure` is `{t: \[hours\], p: \[MPa\]}`, `event` is `{t0, t_end?}` with
    /// `t0` the start of the analysed rate period.
    pub request_json: serde_json::Value,
}

/// Arguments for [`GraphSolve::welltest_sync_rates`](crate::GraphSolve::welltest_sync_rates).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WelltestSyncRatesParams {
    /// The operation's request, as a JSON object or a JSON string. Pressure MPa,
    /// time hours from the start of the rate history, surface rates kSm³/day,
    /// permeability mD, lengths m, viscosity Pa·s, compressibility 1/MPa, wellbore
    /// storage m³/MPa.  `welltest_simulate` takes `{problem, t}`;
    /// `welltest_diagnose` takes `{well, reservoir, fluid, rates, pressure, event,
    /// options?}`; `welltest_fit` takes `{problem, pressure, event, options?,
    /// fit?}`. A `problem` is `{well: {wellbore_radius}, reservoir: {thickness,
    /// porosity, total_compressibility}, fluid: {viscosity,
    /// formation_volume_factor}, rates: \[{t_start, q}\], model: {reservoir, well,
    /// boundary, wellbore}, boundary_options?, params: {name: {value, bounds?,
    /// scale?, fixed?, prior?}}}` with parameter names `k`, `skin`, `pi`, `c`, `d`,
    /// `d1`, `d2`, `re`, `omega`, `lambda`; a parameter without bounds is fixed.
    /// `pressure` is `{t: \[hours\], p: \[MPa\]}`, `event` is `{t0, t_end?}` with
    /// `t0` the start of the analysed rate period.
    pub request_json: serde_json::Value,
}

impl GraphSolve {
    /// Tune the heavy/light split of a composition to match a target surface
    /// GOR (Sm³/Sm³).
    ///
    /// Costs 5 credits, plus 1 per 500 ms beyond the first 2 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn adjust_composition_to_gor(
        &self,
        params: AdjustCompositionToGorParams,
    ) -> Result<ToolResponse> {
        self.call("adjust_composition_to_gor", &params).await
    }

    /// Tune a composition to a target in-situ gas-oil volume ratio (m3/m3) at
    /// given P/T.
    ///
    /// Costs 5 credits, plus 1 per 500 ms beyond the first 2 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn adjust_composition_to_phase_ratio(
        &self,
        params: AdjustCompositionToPhaseRatioParams,
    ) -> Result<ToolResponse> {
        self.call("adjust_composition_to_phase_ratio", &params)
            .await
    }

    /// Aggregate analog wells into a probabilistic type well: P10/P50/P90 EUR,
    /// probability plot, representative declines, optional N-well program
    /// aggregate.
    ///
    /// Costs 2 credits.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn aggregate_type_well(
        &self,
        params: AggregateTypeWellParams,
    ) -> Result<ToolResponse> {
        self.call("aggregate_type_well", &params).await
    }

    /// Source-tagged production allocation (back-allocation): solve the network
    /// and attribute the mass on every edge back to the sources it came from.
    ///
    /// Costs 25 credits, plus 1 per 250 ms beyond the first 5 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn allocate_production(
        &self,
        params: AllocateProductionParams,
    ) -> Result<ToolResponse> {
        self.call("allocate_production", &params).await
    }

    /// Back-calculate head, efficiencies and powers from measured suction and
    /// discharge states by path method, and fit a turbo_machine map to the
    /// points.
    ///
    /// Costs 1 credit, plus 1 per 250 ms beyond the first 0.25 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn analyse_turbo_performance(
        &self,
        params: AnalyseTurboPerformanceParams,
    ) -> Result<ToolResponse> {
        self.call("analyse_turbo_performance", &params).await
    }

    /// Straight-line material-balance tables and fits: from a field's measured
    /// pressures (Havlena-Odeh, Campbell, gas cap, water drive, p/Z, corrected
    /// p/Z, Roach, Cole), or one line over supplied columns.
    ///
    /// Costs 2 credits.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn analyze_material_balance(
        &self,
        params: AnalyzeMaterialBalanceParams,
    ) -> Result<ToolResponse> {
        self.call("analyze_material_balance", &params).await
    }

    /// Analytical aquifer water influx We over a pressure history: Fetkovich
    /// (PSS), Carter-Tracy or van Everdingen-Hurst (USS radial).
    ///
    /// Costs 2 credits.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn calculate_aquifer_influx(
        &self,
        params: CalculateAquiferInfluxParams,
    ) -> Result<ToolResponse> {
        self.call("calculate_aquifer_influx", &params).await
    }

    /// Pressure drop across a choke of known diameter at given rates (Sachdeva
    /// multiphase model, critical/subcritical).
    ///
    /// Costs 1 credit, plus 1 per 250 ms beyond the first 0.25 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn calculate_choke_pressure_drop(
        &self,
        params: CalculateChokePressureDropParams,
    ) -> Result<ToolResponse> {
        self.call("calculate_choke_pressure_drop", &params).await
    }

    /// Size a choke: find the bean diameter that gives a target downstream
    /// pressure at the supplied rates.
    ///
    /// Costs 1 credit.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn calculate_choke_size(
        &self,
        params: CalculateChokeSizeParams,
    ) -> Result<ToolResponse> {
        self.call("calculate_choke_size", &params).await
    }

    /// Compression train on a composition: per stage a turbo machine, an
    /// intercooler on the EOS enthalpy and a scrubber that removes the
    /// condensed liquid; stage and train power, duty, liquid and compositions.
    ///
    /// Costs 1 credit, plus 1 per 250 ms beyond the first 0.25 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn calculate_compression_train(
        &self,
        params: CalculateCompressionTrainParams,
    ) -> Result<ToolResponse> {
        self.call("calculate_compression_train", &params).await
    }

    /// Single-stage centrifugal compressor: outlet P/T and power from inlet
    /// P/T, pressure ratio, and polytropic efficiency.
    ///
    /// Costs 1 credit, plus 1 per 250 ms beyond the first 0.25 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn calculate_compressor(
        &self,
        params: CalculateCompressorParams,
    ) -> Result<ToolResponse> {
        self.call("calculate_compressor", &params).await
    }

    /// Internal CO2/H2S corrosion rate over three models (de Waard-Lotz, sour
    /// with the Mariaca regime factor, NORSOK M-506), with NACE MR0175 region,
    /// inhibited rate and wall allowance.
    ///
    /// Costs 2 credits.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn calculate_corrosion_rate(
        &self,
        params: CalculateCorrosionRateParams,
    ) -> Result<ToolResponse> {
        self.call("calculate_corrosion_rate", &params).await
    }

    /// True critical point of a mixture (Heidemann-Khalil) with a cubic EOS:
    /// critical temperature, pressure, molar volume and Z-factor.
    ///
    /// Costs 5 credits, plus 1 per 500 ms beyond the first 2 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn calculate_critical_point(
        &self,
        params: CalculateCriticalPointParams,
    ) -> Result<ToolResponse> {
        self.call("calculate_critical_point", &params).await
    }

    /// API RP 14E erosional velocity limit (1.22 C / sqrt(rho_mix) in SI), the
    /// actual mixture velocity for a pipe, and the flow at which the pipe
    /// reaches the limit.
    ///
    /// Costs 1 credit.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn calculate_erosional_velocity(
        &self,
        params: CalculateErosionalVelocityParams,
    ) -> Result<ToolResponse> {
        self.call("calculate_erosional_velocity", &params).await
    }

    /// One drive (ESP motor or surface electric motor with its VSD,
    /// transformer, cable and cooling) at a shaft demand: load, current,
    /// voltages, losses, surface power, housing and winding temperatures.
    ///
    /// Costs 1 credit, plus 1 per 250 ms beyond the first 0.25 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn calculate_esp_drive(
        &self,
        params: CalculateEspDriveParams,
    ) -> Result<ToolResponse> {
        self.call("calculate_esp_drive", &params).await
    }

    /// Black-oil PVT properties (Bo, Rs, viscosity, density, Z) of oil / gas /
    /// water at a given P/T using the selected correlations.
    ///
    /// Costs 1 credit.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn calculate_fluid_properties(
        &self,
        params: CalculateFluidPropertiesParams,
    ) -> Result<ToolResponse> {
        self.call("calculate_fluid_properties", &params).await
    }

    /// Gas dew-point pressure from temperature, gas gravity, oil API and
    /// condensate-gas ratio (Ahmadi).
    ///
    /// Costs 1 credit.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn calculate_gas_dew_point(
        &self,
        params: CalculateGasDewPointParams,
    ) -> Result<ToolResponse> {
        self.call("calculate_gas_dew_point", &params).await
    }

    /// Heater/cooler on the network edge's energy balance, in fixed_duty,
    /// fixed_outlet_temperature, approach_temperature or ua mode; returns
    /// outlet P/T and duty.
    ///
    /// Costs 1 credit, plus 1 per 250 ms beyond the first 0.25 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn calculate_heater_cooler(
        &self,
        params: CalculateHeaterCoolerParams,
    ) -> Result<ToolResponse> {
        self.call("calculate_heater_cooler", &params).await
    }

    /// Hydrate formation temperature at a given pressure and gas gravity from
    /// the Towler-Mokhatab screening correlation; H2S and CO2 inputs are
    /// echoed, not applied.
    ///
    /// Costs 1 credit.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn calculate_hydrate_temperature(
        &self,
        params: CalculateHydrateTemperatureParams,
    ) -> Result<ToolResponse> {
        self.call("calculate_hydrate_temperature", &params).await
    }

    /// Deoiling hydrocyclone: calibrated inlet and outlet losses with a
    /// corrected grade curve or a reduced migration model, closed by the exact
    /// carrier-water split; recoveries, outlet oil-in-water, cut sizes and port
    /// pressures.
    ///
    /// Costs 1 credit, plus 1 per 250 ms beyond the first 0.25 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn calculate_hydrocyclone(
        &self,
        params: CalculateHydrocycloneParams,
    ) -> Result<ToolResponse> {
        self.call("calculate_hydrocyclone", &params).await
    }

    /// Outlet temperature after a constant-enthalpy (Joule-Thomson) expansion
    /// to a lower pressure.
    ///
    /// Costs 1 credit, plus 1 per 250 ms beyond the first 0.25 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn calculate_isenthalpic_temperature(
        &self,
        params: CalculateIsenthalpicTemperatureParams,
    ) -> Result<ToolResponse> {
        self.call("calculate_isenthalpic_temperature", &params)
            .await
    }

    /// Joule-Thomson throttle valve: outlet T after an isenthalpic pressure
    /// drop.
    ///
    /// Costs 1 credit, plus 1 per 250 ms beyond the first 0.25 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn calculate_jt_valve(&self, params: CalculateJtValveParams) -> Result<ToolResponse> {
        self.call("calculate_jt_valve", &params).await
    }

    /// Minimum miscibility pressure (MMP) between a reservoir fluid and an
    /// injection gas (mixing-cell method).
    ///
    /// Costs 5 credits, plus 1 per 500 ms beyond the first 2 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn calculate_mmp(&self, params: CalculateMmpParams) -> Result<ToolResponse> {
        self.call("calculate_mmp", &params).await
    }

    /// Multiphase-flow-meter allocation: convert one meter reading (in-situ) to
    /// standard-condition rates with an EOS.
    ///
    /// Costs 25 credits, plus 1 per 250 ms beyond the first 5 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn calculate_mpfm_allocation(
        &self,
        params: CalculateMpfmAllocationParams,
    ) -> Result<ToolResponse> {
        self.call("calculate_mpfm_allocation", &params).await
    }

    /// Multi-stage centrifugal train with optional inter-stage cooling; per-
    /// stage pressure ratios and overall discharge P/T, cooler duty and shaft
    /// power.
    ///
    /// Costs 1 credit, plus 1 per 250 ms beyond the first 0.25 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn calculate_multistage_compressor(
        &self,
        params: CalculateMultistageCompressorParams,
    ) -> Result<ToolResponse> {
        self.call("calculate_multistage_compressor", &params).await
    }

    /// Operating point = IPR intersect VLP for one well and one tubing run.
    /// Generates both curves and finds the stabilised rate and flowing BHP.
    ///
    /// Costs 25 credits, plus 1 per 250 ms beyond the first 5 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn calculate_nodal_analysis(
        &self,
        params: CalculateNodalAnalysisParams,
    ) -> Result<ToolResponse> {
        self.call("calculate_nodal_analysis", &params).await
    }

    /// Watercut / GOR / phase fractions from volumetric phase rates (any flow-
    /// rate units).
    ///
    /// Costs 1 credit.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn calculate_phase_cuts(
        &self,
        params: CalculatePhaseCutsParams,
    ) -> Result<ToolResponse> {
        self.call("calculate_phase_cuts", &params).await
    }

    /// March pressure and temperature along a single straight pipe (one
    /// diameter, length and angle) with heat transfer.
    ///
    /// Costs 3 credits.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn calculate_pipe_traverse(
        &self,
        params: CalculatePipeTraverseParams,
    ) -> Result<ToolResponse> {
        self.call("calculate_pipe_traverse", &params).await
    }

    /// March pressure and temperature along a multi-segment pipe or well, with
    /// the pressure and temperature each given at either end and optional gas
    /// injection.
    ///
    /// Costs 3 credits.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn calculate_pipeline_traverse(
        &self,
        params: CalculatePipelineTraverseParams,
    ) -> Result<ToolResponse> {
        self.call("calculate_pipeline_traverse", &params).await
    }

    /// Multiphase pressure gradient at one point in a pipe using a chosen
    /// correlation. Returns gradient components, holdup, flow regime and
    /// hydraulics.
    ///
    /// Costs 1 credit.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn calculate_pressure_drop(
        &self,
        params: CalculatePressureDropParams,
    ) -> Result<ToolResponse> {
        self.call("calculate_pressure_drop", &params).await
    }

    /// Centrifugal pump or ESP at one suction state on the network pump model:
    /// discharge P/T, head, power, NPSH, per-section operating range and the
    /// drive turning it.
    ///
    /// Costs 1 credit, plus 1 per 250 ms beyond the first 0.25 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn calculate_pump(&self, params: CalculatePumpParams) -> Result<ToolResponse> {
        self.call("calculate_pump", &params).await
    }

    /// Single head-curve lookup: discharge pressure from one head-vs-rate curve
    /// read at one flow with one liquid density. No stages, speed, gas or power
    /// model; see calculate_pump.
    ///
    /// Costs 1 credit.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn calculate_pump_head(
        &self,
        params: CalculatePumpHeadParams,
    ) -> Result<ToolResponse> {
        self.call("calculate_pump_head", &params).await
    }

    /// Find the rates a fixed choke passes for a given pressure drop, holding a
    /// phase or ratio (watercut/GOR/WGR/CGR) fixed.
    ///
    /// Costs 1 credit.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn calculate_rate_from_choke(
        &self,
        params: CalculateRateFromChokeParams,
    ) -> Result<ToolResponse> {
        self.call("calculate_rate_from_choke", &params).await
    }

    /// Reciprocating (positive-displacement) compressor. Mass flow is set by
    /// displacement x speed x volumetric efficiency, not supplied.
    ///
    /// Costs 1 credit, plus 1 per 250 ms beyond the first 0.25 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn calculate_reciprocating_compressor(
        &self,
        params: CalculateReciprocatingCompressorParams,
    ) -> Result<ToolResponse> {
        self.call("calculate_reciprocating_compressor", &params)
            .await
    }

    /// Reid vapour pressure (RVP) of a liquid composition at 100 degF.
    ///
    /// Costs 5 credits, plus 1 per 500 ms beyond the first 2 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn calculate_reid_vapour_pressure(
        &self,
        params: CalculateReidVapourPressureParams,
    ) -> Result<ToolResponse> {
        self.call("calculate_reid_vapour_pressure", &params).await
    }

    /// Bubble- or dew-point pressure of a composition at a temperature, or
    /// bubble- or dew-point temperature at a pressure (cubic EOS).
    ///
    /// Costs 5 credits, plus 1 per 500 ms beyond the first 2 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn calculate_saturation_pressure(
        &self,
        params: CalculateSaturationPressureParams,
    ) -> Result<ToolResponse> {
        self.call("calculate_saturation_pressure", &params).await
    }

    /// Screw (positive-displacement) compressor closed by black-box
    /// efficiencies; mass flow = volumetric efficiency x suction density x
    /// displacement per revolution x shaft speed in rev/s.
    ///
    /// Costs 1 credit, plus 1 per 250 ms beyond the first 0.25 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn calculate_screw_compressor(
        &self,
        params: CalculateScrewCompressorParams,
    ) -> Result<ToolResponse> {
        self.call("calculate_screw_compressor", &params).await
    }

    /// The in-situ inputs trickle_detail reads at one point (densities,
    /// viscosities, tensions, superficial velocities) from standard rates,
    /// pressure, temperature, diameter and a black-oil, table or equation-of-
    /// state fluid.
    ///
    /// Costs 1 credit.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn calculate_trickle_inputs(
        &self,
        params: CalculateTrickleInputsParams,
    ) -> Result<ToolResponse> {
        self.call("calculate_trickle_inputs", &params).await
    }

    /// Single-stage centrifugal turbine/expander: outlet P/T and power
    /// generated from inlet P/T and an expansion pressure ratio (0 < PR < 1).
    ///
    /// Costs 1 credit, plus 1 per 250 ms beyond the first 0.25 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn calculate_turbine(&self, params: CalculateTurbineParams) -> Result<ToolResponse> {
        self.call("calculate_turbine", &params).await
    }

    /// Any network turbo machine (centrifugal simple/mapped/map/multistage,
    /// axial, screw, reciprocating) at one operating point, on a GERG gas or an
    /// EOS composition, with a chosen path method.
    ///
    /// Costs 1 credit, plus 1 per 250 ms beyond the first 0.25 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn calculate_turbo_machine(
        &self,
        params: CalculateTurboMachineParams,
    ) -> Result<ToolResponse> {
        self.call("calculate_turbo_machine", &params).await
    }

    /// Forward OOIP / OGIP from area·thickness·NTG·φ·(1−Sw) ÷ FVF; scalar or
    /// per-realisation arrays, composes with generate_samples /
    /// compute_statistics for probabilistic in-place volumes.
    ///
    /// Costs 2 credits.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn calculate_volumetrics(
        &self,
        params: CalculateVolumetricsParams,
    ) -> Result<ToolResponse> {
        self.call("calculate_volumetrics", &params).await
    }

    /// Brine properties (density, viscosity, compressibility, heat capacity,
    /// enthalpy) with a salinity correction.
    ///
    /// Costs 1 credit.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn calculate_water_properties(
        &self,
        params: CalculateWaterPropertiesParams,
    ) -> Result<ToolResponse> {
        self.call("calculate_water_properties", &params).await
    }

    /// Wax deposition rate on a cold wall from the subcooling and the wax
    /// solubility gradient — thickness in mm/yr and mass flux in g/m2/day.
    ///
    /// Costs 2 credits.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn calculate_wax_deposition_rate(
        &self,
        params: CalculateWaxDepositionRateParams,
    ) -> Result<ToolResponse> {
        self.call("calculate_wax_deposition_rate", &params).await
    }

    /// Critical properties (Tc, Pc, Vc), acentric factor and Watson K of a
    /// pseudo-component from any two of MW / specific gravity / boiling point.
    ///
    /// Costs 1 credit.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn characterize_pseudo_component(
        &self,
        params: CharacterizePseudoComponentParams,
    ) -> Result<ToolResponse> {
        self.call("characterize_pseudo_component", &params).await
    }

    /// Walk a multi-segment pipe with each correlation and compare the
    /// predicted outlet pressure.
    ///
    /// Costs 3 credits.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn compare_pipeline_correlations(
        &self,
        params: ComparePipelineCorrelationsParams,
    ) -> Result<ToolResponse> {
        self.call("compare_pipeline_correlations", &params).await
    }

    /// Run every multiphase pressure-drop correlation (or a subset) on one
    /// segment and compare the predicted gradients.
    ///
    /// Costs 3 credits.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn compare_pressure_drop_correlations(
        &self,
        params: ComparePressureDropCorrelationsParams,
    ) -> Result<ToolResponse> {
        self.call("compare_pressure_drop_correlations", &params)
            .await
    }

    /// Summary statistics (mean/std, percentiles, histogram, CDF) over labelled
    /// output columns, plus optional input→output correlation sensitivity;
    /// network-agnostic (e.g. NPV/EUR from an external model).
    ///
    /// Costs 2 credits.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn compute_statistics(
        &self,
        params: ComputeStatisticsParams,
    ) -> Result<ToolResponse> {
        self.call("compute_statistics", &params).await
    }

    /// Turn an EOS composition into a black-oil fluid: an oil matched to its
    /// separator test and differential liberation, or a gas with its
    /// condensate-gas ratio.
    ///
    /// Costs 5 credits, plus 1 per 500 ms beyond the first 2 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn convert_to_black_oil(
        &self,
        params: ConvertToBlackOilParams,
    ) -> Result<ToolResponse> {
        self.call("convert_to_black_oil", &params).await
    }

    /// Convert a value between units (pressure, rate, temperature, length,
    /// area, ...).
    ///
    /// Free.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn convert_units(&self, params: ConvertUnitsParams) -> Result<ToolResponse> {
        self.call("convert_units", &params).await
    }

    /// Hydrate, corrosion and erosion screening along a whole line, each
    /// reporting the controlling sample — index, length, pressure and
    /// temperature — not just a worst-case number.
    ///
    /// Costs 8 credits, plus 1 per 250 ms beyond the first 4 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn evaluate_flow_assurance_profile(
        &self,
        params: EvaluateFlowAssuranceProfileParams,
    ) -> Result<ToolResponse> {
        self.call("evaluate_flow_assurance_profile", &params).await
    }

    /// History-match a decline model (Arps / mod-hyperbolic / Duong / SEPD /
    /// PLE) to a time/rate history with optional outlier rejection; omit kind
    /// to auto-select by R².
    ///
    /// Costs 2 credits.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn fit_decline(&self, params: FitDeclineParams) -> Result<ToolResponse> {
        self.call("fit_decline", &params).await
    }

    /// Flash a composition through a separator train to stock-tank: GOR, oil
    /// density, specific gravity and API gravity, gas gravity.
    ///
    /// Costs 5 credits, plus 1 per 500 ms beyond the first 2 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn flash_to_surface(&self, params: FlashToSurfaceParams) -> Result<ToolResponse> {
        self.call("flash_to_surface", &params).await
    }

    /// Forecast a field of tanks beyond its history: rates in and pressures
    /// out, or pressures in and production out, with the gas-oil ratio and
    /// water cut from the tank's fractional flow or its last history.
    ///
    /// Costs 100 credits, plus 1 per 100 ms beyond the first 10 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn forecast_material_balance(
        &self,
        params: ForecastMaterialBalanceParams,
    ) -> Result<ToolResponse> {
        self.call("forecast_material_balance", &params).await
    }

    /// Generate a decline curve (rate + cumulative) from known parameters:
    /// Arps, modified-hyperbolic, Duong, stretched-exponential (SEPD), power-
    /// law-exponential (PLE).
    ///
    /// Costs 2 credits.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn generate_decline(&self, params: GenerateDeclineParams) -> Result<ToolResponse> {
        self.call("generate_decline", &params).await
    }

    /// Inflow performance relationship (IPR) curve for one well; real physics
    /// per point. Required inputs depend on ipr_model (19 models).
    ///
    /// Costs 5 credits, plus 1 per 500 ms beyond the first 2 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn generate_ipr_curve(&self, params: GenerateIprCurveParams) -> Result<ToolResponse> {
        self.call("generate_ipr_curve", &params).await
    }

    /// Two-phase P-T envelope (dew/bubble locus + critical point) of a
    /// composition (Peng-Robinson or SRK).
    ///
    /// Costs 5 credits, plus 1 per 500 ms beyond the first 2 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn generate_phase_envelope(
        &self,
        params: GeneratePhaseEnvelopeParams,
    ) -> Result<ToolResponse> {
        self.call("generate_phase_envelope", &params).await
    }

    /// Draw Monte-Carlo / LHS / Sobol samples from named distributions
    /// (Normal/Uniform/LogNormal/Triangular/Beta/PERT/Discrete) with optional
    /// correlations; simple or Saltelli design; network-agnostic, feeds any
    /// model.
    ///
    /// Costs 5 credits, plus 1 per 500 ms beyond the first 3 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn generate_samples(&self, params: GenerateSamplesParams) -> Result<ToolResponse> {
        self.call("generate_samples", &params).await
    }

    /// Dimensionless transient type-curve surface (pD/qD, Bourdet derivative)
    /// for a transient ipr_model, with the dimensionless groups derived from
    /// the geometry.
    ///
    /// Costs 25 credits, plus 1 per 250 ms beyond the first 5 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn generate_type_curve(
        &self,
        params: GenerateTypeCurveParams,
    ) -> Result<ToolResponse> {
        self.call("generate_type_curve", &params).await
    }

    /// Critical properties (Tc, Pc in MPa, omega, MW) of a single EOS component
    /// by database name or short code.
    ///
    /// Free.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn get_eos_component(&self, params: GetEosComponentParams) -> Result<ToolResponse> {
        self.call("get_eos_component", &params).await
    }

    /// Import a PVTsim .prp fluid file (text) as a composition for the PVT,
    /// process-graph and MPFM tools.
    ///
    /// Costs 1 credit.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn import_prp_fluid(&self, params: ImportPrpFluidParams) -> Result<ToolResponse> {
        self.call("import_prp_fluid", &params).await
    }

    /// List the available correlations, optionally filtered by category.
    ///
    /// Free.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn list_correlations(&self, params: ListCorrelationsParams) -> Result<ToolResponse> {
        self.call("list_correlations", &params).await
    }

    /// List the network edge types by name (no_pressure_loss, pipe, choke,
    /// compressor, ...) and the fields of their data blocks.
    ///
    /// Free.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn list_edge_types(&self) -> Result<ToolResponse> {
        self.call("list_edge_types", &serde_json::json!({})).await
    }

    /// Peng-Robinson binary interaction parameters for a component.
    ///
    /// Free.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn list_eos_binary_interactions(
        &self,
        params: ListEosBinaryInteractionsParams,
    ) -> Result<ToolResponse> {
        self.call("list_eos_binary_interactions", &params).await
    }

    /// List the component names in the built-in equation-of-state database and
    /// the short codes (C1, CO2, iC4, ...) the compositional tools also accept.
    ///
    /// Free.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn list_eos_components(&self) -> Result<ToolResponse> {
        self.call("list_eos_components", &serde_json::json!({}))
            .await
    }

    /// The model vocabularies the flow-assurance tools accept — hydrate, wax,
    /// asphaltene, corrosion and scale models with their tier, plus how wax
    /// formers are identified, inhibitor names, vdWP guests, the scale risk
    /// bands, the NACE MR0175 regions and the API RP 14E service classes.
    ///
    /// Free.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn list_flow_assurance_models(&self) -> Result<ToolResponse> {
        self.call("list_flow_assurance_models", &serde_json::json!({}))
            .await
    }

    /// List the black-oil fluid types (oil, gas, water): configuration fields,
    /// correlation names and defaults, and the reported property keys with
    /// units.
    ///
    /// Free.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn list_fluid_types(&self) -> Result<ToolResponse> {
        self.call("list_fluid_types", &serde_json::json!({})).await
    }

    /// List the network node types by name (fixed_rate_source,
    /// fixed_pressure_source, pressure_dependent_source, network_node,
    /// fixed_pressure_sink, fixed_rate_sink) and their fields.
    ///
    /// Free.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn list_node_types(&self) -> Result<ToolResponse> {
        self.call("list_node_types", &serde_json::json!({})).await
    }

    /// Which of the three transient schemes to use, what each carries, and the
    /// conventions every transient request shares.
    ///
    /// Free.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn list_transient_solvers(&self) -> Result<ToolResponse> {
        self.call("list_transient_solvers", &serde_json::json!({}))
            .await
    }

    /// Fit A and B of the fetkovich_ab oil deliverability equation q = A·(pr −
    /// psat) + B·(psat² − pwf²) to test points.
    ///
    /// Costs 100 credits, plus 1 per 100 ms beyond the first 10 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn match_fetkovich_ab(&self, params: MatchFetkovichAbParams) -> Result<ToolResponse> {
        self.call("match_fetkovich_ab", &params).await
    }

    /// Fit A and B of the forchheimer_ab gas deliverability equation pr² − pwf²
    /// = A·q + B·q² to test points.
    ///
    /// Costs 100 credits, plus 1 per 100 ms beyond the first 10 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn match_forchheimer_ab(
        &self,
        params: MatchForchheimerAbParams,
    ) -> Result<ToolResponse> {
        self.call("match_forchheimer_ab", &params).await
    }

    /// Match a field of tanks to measured reservoir pressures: zone and
    /// connection properties moved between limits by an interior-point least-
    /// squares search, with standard errors and correlations.
    ///
    /// Costs 100 credits, plus 1 per 100 ms beyond the first 10 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn match_material_balance(
        &self,
        params: MatchMaterialBalanceParams,
    ) -> Result<ToolResponse> {
        self.call("match_material_balance", &params).await
    }

    /// Unified matching dispatcher: fit productivity_index / skin /
    /// forchheimer_ab / fetkovich_ab, routed by match_target or ipr_model.
    ///
    /// Costs 100 credits, plus 1 per 100 ms beyond the first 10 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn match_parameters(&self, params: MatchParametersParams) -> Result<ToolResponse> {
        self.call("match_parameters", &params).await
    }

    /// Fit the pi model's productivity index to observed (oil rate, flowing-
    /// BHP) test points.
    ///
    /// Costs 100 credits, plus 1 per 100 ms beyond the first 10 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn match_productivity_index(
        &self,
        params: MatchProductivityIndexParams,
    ) -> Result<ToolResponse> {
        self.call("match_productivity_index", &params).await
    }

    /// Match a black-oil fluid to measured lab data (bubble point, Rs, Bo,
    /// viscosity) with a multiplier and shift on each property.
    ///
    /// Costs 100 credits, plus 1 per 100 ms beyond the first 10 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn match_pvt(&self, params: MatchPvtParams) -> Result<ToolResponse> {
        self.call("match_pvt", &params).await
    }

    /// Fit the mechanical skin of a darcy or fetkovich model to observed (oil
    /// rate, flowing-BHP) test points.
    ///
    /// Costs 100 credits, plus 1 per 100 ms beyond the first 10 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn match_skin(&self, params: MatchSkinParams) -> Result<ToolResponse> {
        self.call("match_skin", &params).await
    }

    /// Optimise a network: move control variables within bounds to maximise /
    /// minimise an objective (phase rate, revenue, pressure drop, power,
    /// deviation from measurements) under rate / pressure / temperature /
    /// velocity / power / pump / resource constraints. The optimisation
    /// counterpart of solve_network.
    ///
    /// Costs 100 credits, plus 1 per 100 ms beyond the first 10 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn optimise_network(&self, params: OptimiseNetworkParams) -> Result<ToolResponse> {
        self.call("optimise_network", &params).await
    }

    /// How much CO2 and H2S is dissolved in the produced water, and the in-situ
    /// pH that leaves — the brine pH the corrosion models should consume
    /// instead of a condensed-water estimate.
    ///
    /// Costs 2 credits.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn partition_acid_gas_in_water(
        &self,
        params: PartitionAcidGasInWaterParams,
    ) -> Result<ToolResponse> {
        self.call("partition_acid_gas_in_water", &params).await
    }

    /// Rate-transient-analysis diagnostics (Blasingame, Agarwal-Gardner,
    /// Bourdet) with material-balance time and pseudo-time, from a
    /// time/rate/pressure history.
    ///
    /// Costs 25 credits, plus 1 per 250 ms beyond the first 5 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn rta_diagnostics(&self, params: RtaDiagnosticsParams) -> Result<ToolResponse> {
        self.call("rta_diagnostics", &params).await
    }

    /// Constant composition expansion (CCE) PVT experiment.
    ///
    /// Costs 5 credits, plus 1 per 500 ms beyond the first 2 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn run_cce(&self, params: RunCceParams) -> Result<ToolResponse> {
        self.call("run_cce", &params).await
    }

    /// Constant volume depletion (CVD) PVT experiment (gas condensate /
    /// volatile oil).
    ///
    /// Costs 5 credits, plus 1 per 500 ms beyond the first 2 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn run_cvd(&self, params: RunCvdParams) -> Result<ToolResponse> {
        self.call("run_cvd", &params).await
    }

    /// Differential liberation expansion (DLE) PVT experiment.
    ///
    /// Costs 5 credits, plus 1 per 500 ms beyond the first 2 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn run_dle(&self, params: RunDleParams) -> Result<ToolResponse> {
        self.call("run_dle", &params).await
    }

    /// EOS flash of a composition (Peng-Robinson default, SRK, or GERG-2008 for
    /// single-phase gas): PT, PH or PS; phase split, K-values, phase densities,
    /// and optionally each phase's viscosity, enthalpy, entropy and heat
    /// capacities. Pressure in MPa.
    ///
    /// Costs 5 credits, plus 1 per 500 ms beyond the first 2 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn run_eos_flash(&self, params: RunEosFlashParams) -> Result<ToolResponse> {
        self.call("run_eos_flash", &params).await
    }

    /// Time-series production forecast: march a network through time, solving
    /// or optimising each step with decline curves, scheduled events and
    /// transient-IPR wells; returns per-timestep rates and cumulatives.
    ///
    /// Costs 100 credits, plus 1 per 100 ms beyond the first 10 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn run_forecast(&self, params: RunForecastParams) -> Result<ToolResponse> {
        self.call("run_forecast", &params).await
    }

    /// Gas-reservoir depletion study: p/z, Bg, recovery factor and retrograde
    /// liquid per pressure step.
    ///
    /// Costs 5 credits, plus 1 per 500 ms beyond the first 2 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn run_gas_depletion(&self, params: RunGasDepletionParams) -> Result<ToolResponse> {
        self.call("run_gas_depletion", &params).await
    }

    /// Tank material balance over oil, gas and gas-condensate reservoir zones
    /// (STOIIP/GIIP, cumulative production, pressure decline, gas cap, aquifer,
    /// connections, overpressured gas, equation-of-state condensate with an oil
    /// leg).
    ///
    /// Costs 25 credits, plus 1 per 250 ms beyond the first 5 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn run_material_balance(
        &self,
        params: RunMaterialBalanceParams,
    ) -> Result<ToolResponse> {
        self.call("run_material_balance", &params).await
    }

    /// Mixing-cell miscibility test at one pressure: forward and backward
    /// contact series and whether either reached miscibility.
    ///
    /// Costs 5 credits, plus 1 per 500 ms beyond the first 2 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn run_mmp_probe(&self, params: RunMmpProbeParams) -> Result<ToolResponse> {
        self.call("run_mmp_probe", &params).await
    }

    /// Trace component compositions through an already-solved network.
    ///
    /// Costs 25 credits, plus 1 per 250 ms beyond the first 5 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn run_molecule_tracking(
        &self,
        params: RunMoleculeTrackingParams,
    ) -> Result<ToolResponse> {
        self.call("run_molecule_tracking", &params).await
    }

    /// Nodal analysis of one well inside a network: IPR sweep, VLP by full
    /// network solves, their operating point, and optional sensitivity
    /// overlays.
    ///
    /// Costs 100 credits, plus 1 per 100 ms beyond the first 10 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn run_nodal_study(&self, params: RunNodalStudyParams) -> Result<ToolResponse> {
        self.call("run_nodal_study", &params).await
    }

    /// Sensitivity / parametric study over a network (single-variable sweep,
    /// tornado, two-factor grid, Monte Carlo, envelope map); returns every run
    /// plus the study's summary.
    ///
    /// Costs 100 credits, plus 1 per 100 ms beyond the first 10 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn run_parametric_study(
        &self,
        params: RunParametricStudyParams,
    ) -> Result<ToolResponse> {
        self.call("run_parametric_study", &params).await
    }

    /// Steady-state compositional flowsheet of Source, Separator, Mixer,
    /// Splitter and Sink nodes (no heaters or compressors), with recycle loops.
    ///
    /// Costs 25 credits, plus 1 per 250 ms beyond the first 5 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn run_process_graph(&self, params: RunProcessGraphParams) -> Result<ToolResponse> {
        self.call("run_process_graph", &params).await
    }

    /// Run several PVT experiments on one EOS fluid against lab data: per-field
    /// residuals and a weighted objective (evaluation, not tuning).
    ///
    /// Costs 5 credits, plus 1 per 500 ms beyond the first 2 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn run_pvt_regression_suite(
        &self,
        params: RunPvtRegressionSuiteParams,
    ) -> Result<ToolResponse> {
        self.call("run_pvt_regression_suite", &params).await
    }

    /// Multi-stage separator test to stock-tank: stage GOR, FVF, stock-tank oil
    /// density.
    ///
    /// Costs 5 credits, plus 1 per 500 ms beyond the first 2 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn run_separator_test(&self, params: RunSeparatorTestParams) -> Result<ToolResponse> {
        self.call("run_separator_test", &params).await
    }

    /// Swelling test: add injection gas/solvent and report saturation
    /// pressure + swelling factor per step.
    ///
    /// Costs 5 credits, plus 1 per 500 ms beyond the first 2 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn run_swelling_test(&self, params: RunSwellingTestParams) -> Result<ToolResponse> {
        self.call("run_swelling_test", &params).await
    }

    /// Transient multiphase pipe flow, fully implicit three-zone six-field
    /// (Graphsolve-Field): for severe slugging and countercurrent flow.
    ///
    /// Costs 250 credits, plus 1 per 50 ms beyond the first 30 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn run_transient_field(
        &self,
        params: RunTransientFieldParams,
    ) -> Result<ToolResponse> {
        self.call("run_transient_field", &params).await
    }

    /// Transient multiphase pipe flow, semi-implicit three-fluid (Graphsolve-
    /// Flux): the general-purpose scheme, carrying temperature, the oil/water
    /// split and salinity.
    ///
    /// Costs 250 credits, plus 1 per 50 ms beyond the first 30 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn run_transient_flux(&self, params: RunTransientFluxParams) -> Result<ToolResponse> {
        self.call("run_transient_flux", &params).await
    }

    /// Transient multiphase pipe flow, explicit Godunov/Rusanov drift flux
    /// (Graphsolve-Wave): the only scheme that resolves pressure waves.
    ///
    /// Costs 250 credits, plus 1 per 50 ms beyond the first 30 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn run_transient_wave(&self, params: RunTransientWaveParams) -> Result<ToolResponse> {
        self.call("run_transient_wave", &params).await
    }

    /// De Boer (1995) asphaltene-onset screening from in-situ undersaturation
    /// and live-oil density; four-bin risk classification.
    ///
    /// Costs 2 credits.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn screen_asphaltene_risk(
        &self,
        params: ScreenAsphalteneRiskParams,
    ) -> Result<ToolResponse> {
        self.call("screen_asphaltene_risk", &params).await
    }

    /// Hydrate formation temperature and margin at a live state, over four
    /// models (Towler-Mokhatab screening or vdW-Platteeuw sI / sII / combined),
    /// with Hammerschmidt inhibitor depression.
    ///
    /// Costs 2 credits.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn screen_hydrate_risk(
        &self,
        params: ScreenHydrateRiskParams,
    ) -> Result<ToolResponse> {
        self.call("screen_hydrate_risk", &params).await
    }

    /// Turner critical-velocity screen for gas-well liquid loading: critical
    /// velocity, ratio and a loading flag.
    ///
    /// Costs 2 credits.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn screen_liquid_loading(
        &self,
        params: ScreenLiquidLoadingParams,
    ) -> Result<ToolResponse> {
        self.call("screen_liquid_loading", &params).await
    }

    /// Mineral-scale saturation indices from a produced-water ion analysis —
    /// calcite, aragonite, siderite, barite, celestite, gypsum, anhydrite and
    /// halite — with the precipitable mass and the limiting ion.
    ///
    /// Costs 2 credits.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn screen_scale_risk(&self, params: ScreenScaleRiskParams) -> Result<ToolResponse> {
        self.call("screen_scale_risk", &params).await
    }

    /// Wax appearance temperature and margin over three tiers: a C7+ screening
    /// correlation, the Won multi-solid SLE, or the non-ideal SLE flash with
    /// per-component solid fractions, measured melting data and the solubility
    /// gradient for the deposition rate.
    ///
    /// Costs 2 credits.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn screen_wax_risk(&self, params: ScreenWaxRiskParams) -> Result<ToolResponse> {
        self.call("screen_wax_risk", &params).await
    }

    /// Solve a complete production network (Newton-Raphson): pressures,
    /// temperatures and rates at every node and edge. The headline tool.
    ///
    /// Costs 25 credits, plus 1 per 250 ms beyond the first 5 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn solve_network(&self, params: SolveNetworkParams) -> Result<ToolResponse> {
        self.call("solve_network", &params).await
    }

    /// Data-reconciliation solve (MAP): reconcile pressure gauges and rate
    /// meters, each with a variance, against the network physics and estimate
    /// uncertain source inputs, returning posterior variances and the
    /// measurement with the largest misfit (map_diagnostics.worst_measurement).
    ///
    /// Costs 25 credits, plus 1 per 250 ms beyond the first 5 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn solve_network_map(&self, params: SolveNetworkMapParams) -> Result<ToolResponse> {
        self.call("solve_network_map", &params).await
    }

    /// Split a heavy/plus fraction into N pseudo-components (gamma
    /// distribution). Front half of building a matched compositional fluid.
    ///
    /// Costs 5 credits, plus 1 per 500 ms beyond the first 2 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn split_plus_fraction(
        &self,
        params: SplitPlusFractionParams,
    ) -> Result<ToolResponse> {
        self.call("split_plus_fraction", &params).await
    }

    /// Compute the flowing-BHP history from a rate history (transient
    /// superposition).
    ///
    /// Costs 25 credits, plus 1 per 250 ms beyond the first 5 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn transient_bhp_history(
        &self,
        params: TransientBhpHistoryParams,
    ) -> Result<ToolResponse> {
        self.call("transient_bhp_history", &params).await
    }

    /// Compute the rate history from a pressure history (transient
    /// superposition).
    ///
    /// Costs 25 credits, plus 1 per 250 ms beyond the first 5 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn transient_rate_history(
        &self,
        params: TransientRateHistoryParams,
    ) -> Result<ToolResponse> {
        self.call("transient_rate_history", &params).await
    }

    /// TRICKLE's three-phase flow structure at one point, as the transient
    /// solvers read it: regime weights, the nine fields, slug unit, cores, oil-
    /// water structure and the forces per phase and interface, with optional
    /// imposed states.
    ///
    /// Costs 1 credit.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn trickle_detail(&self, params: TrickleDetailParams) -> Result<ToolResponse> {
        self.call("trickle_detail", &params).await
    }

    /// Regress MPFM allocation parameters against measured observation rows
    /// (inverse of calculate_mpfm_allocation).
    ///
    /// Costs 100 credits, plus 1 per 100 ms beyond the first 10 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn tune_mpfm_allocation(
        &self,
        params: TuneMpfmAllocationParams,
    ) -> Result<ToolResponse> {
        self.call("tune_mpfm_allocation", &params).await
    }

    /// Pre-flight check a network payload without solving (runs the same build
    /// step solve_network does). Run this first when assembling a network.
    ///
    /// Free.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn validate_solver_payload(
        &self,
        params: ValidateSolverPayloadParams,
    ) -> Result<ToolResponse> {
        self.call("validate_solver_payload", &params).await
    }

    /// Pressure-rate deconvolution (von Schroeter) of a multi-rate history into
    /// the well's constant-unit-rate response and its derivative, with the
    /// initial pressure, regularisation by the discrepancy principle, per-
    /// period misfits and regime identification of the result.
    ///
    /// Costs 1 credit.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn welltest_deconvolve(
        &self,
        params: WelltestDeconvolveParams,
    ) -> Result<ToolResponse> {
        self.call("welltest_deconvolve", &params).await
    }

    /// Shut-in, falloff, drawdown and injection detection: every candidate with
    /// onset, features, score, class and reason codes.
    ///
    /// Costs 2 credits.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn welltest_detect(&self, params: WelltestDetectParams) -> Result<ToolResponse> {
        self.call("welltest_detect", &params).await
    }

    /// Pressure change and Bourdet derivative of a measured buildup or drawdown
    /// against the superposition time, with a semilog line (k, skin, p*) and
    /// the radius of investigation.
    ///
    /// Costs 2 credits.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn welltest_diagnose(&self, params: WelltestDiagnoseParams) -> Result<ToolResponse> {
        self.call("welltest_diagnose", &params).await
    }

    /// Bounded Levenberg–Marquardt regression of a pressure-transient model on
    /// measured data with calibrated 95% intervals, correlations and residual
    /// diagnostics.
    ///
    /// Costs 100 credits, plus 1 per 100 ms beyond the first 10 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn welltest_fit(&self, params: WelltestFitParams) -> Result<ToolResponse> {
        self.call("welltest_fit", &params).await
    }

    /// Gauge quality control: resolution, noise floor, spikes, gaps, frozen
    /// stretches, out-of-range samples; nothing dropped.
    ///
    /// Costs 1 credit.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn welltest_qc(&self, params: WelltestQcParams) -> Result<ToolResponse> {
        self.call("welltest_qc", &params).await
    }

    /// Rate-transient diagnostics of a production history: material-balance
    /// time, Blasingame and NPI integrals and derivatives, Agarwal-Gardner
    /// coordinates, flowing material balance (pore volume, in place; with a
    /// tank description, for gas and for oil below its bubble point, with a
    /// P10/P50/P90 range) and an Arps decline with P10/P50/P90 forecast.
    ///
    /// Costs 1 credit.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn welltest_rta_diagnose(
        &self,
        params: WelltestRtaDiagnoseParams,
    ) -> Result<ToolResponse> {
        self.call("welltest_rta_diagnose", &params).await
    }

    /// Match the reservoir model to the whole production history (variable
    /// rate, variable pressure) by superposition; returns the fitted parameters
    /// with intervals and the model pressure at the fitted samples.
    ///
    /// Costs 1 credit.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn welltest_rta_fit(&self, params: WelltestRtaFitParams) -> Result<ToolResponse> {
        self.call("welltest_rta_fit", &params).await
    }

    /// Constant-pressure production forecast from the fitted reservoir model,
    /// honouring the pressure history by superposition, with P10/P50/P90 bands
    /// from the fit covariance.
    ///
    /// Costs 1 credit.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn welltest_rta_forecast(
        &self,
        params: WelltestRtaForecastParams,
    ) -> Result<ToolResponse> {
        self.call("welltest_rta_forecast", &params).await
    }

    /// Forward pressure-transient model of one well for a rate history:
    /// Laplace-domain composition of reservoir, well, boundary, skin and
    /// storage, superposed in time.
    ///
    /// Costs 2 credits.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn welltest_simulate(&self, params: WelltestSimulateParams) -> Result<ToolResponse> {
        self.call("welltest_simulate", &params).await
    }

    /// p* by Horner on the radial plateau, average drainage pressure (MBH
    /// through the model, or Dietz), shut-in pressure at a reference elapsed
    /// time.
    ///
    /// Costs 2 credits.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn welltest_static_pressure(
        &self,
        params: WelltestStaticPressureParams,
    ) -> Result<ToolResponse> {
        self.call("welltest_static_pressure", &params).await
    }

    /// Record the engineer's accept-or-reject decision on a needs_review event;
    /// returns the chained snapshot.
    ///
    /// Costs 1 credit.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn welltest_surveillance_review(
        &self,
        params: WelltestSurveillanceReviewParams,
    ) -> Result<ToolResponse> {
        self.call("welltest_surveillance_review", &params).await
    }

    /// One pass of the time-lapse well-test loop: detect, synchronise, fit
    /// against the reference, decide, notify; returns the chained snapshot.
    ///
    /// Costs 100 credits, plus 1 per 100 ms beyond the first 10 s of compute.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn welltest_surveillance_step(
        &self,
        params: WelltestSurveillanceStepParams,
    ) -> Result<ToolResponse> {
        self.call("welltest_surveillance_step", &params).await
    }

    /// Step rate history aligned to an event: zero from t0, full detail before
    /// it, earlier history merged with volume conserved.
    ///
    /// Costs 1 credit.
    ///
    /// # Errors
    ///
    /// [`Error::SolverDidNotConverge`](crate::Error::SolverDidNotConverge)
    /// when the calculation ran and produced no answer, which is charged.
    /// Every other variant means nothing was computed and nothing was billed.
    pub async fn welltest_sync_rates(
        &self,
        params: WelltestSyncRatesParams,
    ) -> Result<ToolResponse> {
        self.call("welltest_sync_rates", &params).await
    }
}
