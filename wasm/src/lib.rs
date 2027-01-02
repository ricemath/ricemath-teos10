//! Numbered plain C ABI calls for all 94 functions.
//! One instance is for one thread; a Rust panic is a WebAssembly trap.
//! The module allocates its argument and result lists.
mod bulk_stats;
use core::cell::RefCell;
use core::ffi::{CStr, c_char};
use ricemath_teos10::uncertain::{Propagated, UncertainError};
use ricemath_teos10::{ExactNumber, Float};
use ricemath_teos10_capi::propagate::fault_of_uncertain;
use ricemath_teos10_capi::{RmTeos10ErrorDetail, fault_of};
/// A malformed ABI request or a core thermodynamic error.
#[derive(Debug)]
pub enum Fault {
    /// Unknown number, wrong argument count or invalid derivative encoding.
    BadCall(&'static str),
    /// An error encoded in the same way as the C library.
    Core(ricemath_teos10_capi::Fault),
}
/// The request could not be decoded.
pub const RM_TEOS10_WASM_BAD_CALL: i32 = 100;
fn order(value: f64) -> Result<u32, Fault> {
    (0..=255)
        .find(|&n| f64::from(n).partial_cmp(&value) == Some(core::cmp::Ordering::Equal))
        .ok_or(Fault::BadCall("orders must be whole numbers from 0 to 255"))
}
/// Results of an array function as a list: an array or a triple.
trait Items<T> {
    fn items(self) -> Vec<T>;
}
impl<T, const N: usize> Items<T> for [T; N] {
    fn items(self) -> Vec<T> {
        Vec::from(self)
    }
}
impl<T> Items<T> for (T, T) {
    fn items(self) -> Vec<T> {
        vec![self.0, self.1]
    }
}
impl<T> Items<T> for (T, T, T) {
    fn items(self) -> Vec<T> {
        vec![self.0, self.1, self.2]
    }
}

/// One output of an uncertain call: nothing computed, or value, deviation, note and gradient.
type Field<T, const N: usize> = Result<Propagated<T, N>, UncertainError>;
/// Note of an output with a `near_limit` warning: kind 1 plus 256 times the input position + 1.
const NEAR_LIMIT: f64 = 1.0;
/// Note of an unavailable output.
const UNAVAILABLE: f64 = 2.0;
/// Runs an uncertain call of `N` inputs and `M` outputs. `args` holds `N` values and `N`
/// standard deviations (independent inputs). It appends for each output the value, the standard
/// deviation, the note and the `N` gradient entries; `text` gets the input names and the reasons.
fn uncertain<T: Float, const N: usize, const M: usize>(
    names: &[&'static str; N],
    args: &[f64],
    out: &mut Vec<f64>,
    text: &mut Vec<u8>,
    f: impl FnOnce([T; N], [T; N], Option<&[[T; N]; N]>) -> Result<[Field<T, N>; M], UncertainError>,
) -> Result<(), Fault> {
    if args.len() != 2 * N {
        return Err(Fault::BadCall("wrong argument count"));
    }
    let nan = T::from_f64(f64::NAN);
    let value: [T; N] = core::array::from_fn(|i| args.get(i).copied().map_or(nan, T::from_f64));
    let std_dev: [T; N] =
        core::array::from_fn(|i| args.get(N + i).copied().map_or(nan, T::from_f64));
    let fields = f(value, std_dev, None).map_err(|e| Fault::Core(fault_of_uncertain(&e, names)))?;
    if let Some(Err(e)) = fields.first().filter(|_| fields.iter().all(Result::is_err)) {
        return Err(Fault::Core(fault_of_uncertain(e, names)));
    }
    text.extend(names.join(",").bytes());
    for field in &fields {
        text.push(b'\n');
        match field {
            Ok(p) => {
                let note = p.output.warning.map_or(0.0, |w| {
                    let at = names
                        .iter()
                        .position(|n| *n == w.input)
                        .map_or(0, |i| i + 1);
                    NEAR_LIMIT + 256.0 * f64::from(u32::try_from(at).unwrap_or(0))
                });
                out.extend([p.output.value.to_f64(), p.output.std_dev.to_f64(), note]);
                out.extend(p.gradient.iter().map(|g| g.to_f64()));
            }
            Err(e) => {
                out.extend([f64::NAN, f64::NAN, UNAVAILABLE]);
                out.extend([f64::NAN; N]);
                if let UncertainError::Unavailable(u) = e {
                    text.extend(u.reason.bytes());
                }
            }
        }
    }
    Ok(())
}
include!("uncertain_exports.rs");
macro_rules! table {
    ($( $number:literal, $name:literal, $module:ident::$function:ident,
        [$($order:ident),*], [$($arg:ident),+]; )+
        @array $( $an:literal, $aname:literal, $amod:ident::$afn:ident, [$($aarg:ident),+]; )+
        @strf $( $sn:literal, $sname:literal, $smod:ident::$sfn:ident; )+
        @profile $profile:literal, $pm:ident::$pf:ident;) => {
        /// Function names in numbered call order, without the C prefix or f32 suffix.
        pub const FUNCTION_NAMES: [&CStr; 94] = {
            let mut names = [$profile; 94];
            $(names[$number] = $name;)+
            $(names[$an] = $aname;)+
            $(names[$sn] = $sname;)+
            names[93] = c"turner_profile";
            names
        };
        /// Calls the core with arguments rounded to `T`, replacing `out` on success.
        ///
        /// # Errors
        /// Returns `BadCall` for malformed requests, or `Core` for a core error.
        pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
            out.clear();
            match function {
                $($number => {
                    let [$($order,)* $($arg),+] = args else { return Err(Fault::BadCall("wrong argument count")); };
                    $(let $order = order(*$order)?;)*
                    $(let $arg = T::from_f64(*$arg);)+
                    let value = ricemath_teos10::$module::$function($($order,)* $($arg),+)
                        .map_err(|e| Fault::Core(fault_of(&e, &[$(stringify!($order),)* $(stringify!($arg)),+])))?;
                    out.push(value.to_f64());
                    Ok(())
                },)+
                $($an => {
                    let [$($aarg),+] = args else { return Err(Fault::BadCall("wrong argument count")); };
                    $(let $aarg = T::from_f64(*$aarg);)+
                    let value = ricemath_teos10::$amod::$afn($($aarg),+)
                        .map_err(|e| Fault::Core(fault_of(&e, &[$(stringify!($aarg)),+])))?;
                    out.extend(value.items().into_iter().map(|item| item.to_f64()));
                    Ok(())
                },)+
                37 => profile::<T>(args, out),
                93 => turner::<T>(args, out),
                $($sn => strf::<T>(ricemath_teos10::$smod::$sfn, args, out),)+
                _ => Err(Fault::BadCall("unknown function number")),
            }
        }
        fn turner<T: Float>(args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
            if args.len() % 3 != 0 { return Err(Fault::BadCall("turner_profile needs three equal lists")); }
            let n = args.len() / 3;
            let values: Vec<T> = args.iter().copied().map(T::from_f64).collect();
            let (sa, rest) = values.split_at(n);
            let (ct, p) = rest.split_at(n);
            let m = n.saturating_sub(1);
            let (mut tu, mut rr, mut mid) = (vec![T::ZERO; m], vec![T::ZERO; m], vec![T::ZERO; m]);
            let inputs = if n < 2 { &["sa", "ct", "p", "tu", "rsubrho", "p_mid"][..] } else { &[] };
            let (sa, ct, p) = if n < 2 { (&[][..], &[][..], &[][..]) } else { (sa, ct, p) };
            ricemath_teos10::stability::turner_profile(sa, ct, p, &mut tu, &mut rr, &mut mid)
                .map_err(|e| Fault::Core(fault_of(&e, inputs)))?;
            out.extend(tu.into_iter().chain(rr).chain(mid).map(Float::to_f64));
            Ok(())
        }
        fn profile<T: Float>(args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
            let Some((&grav, values)) = args.split_first() else { return Err(Fault::BadCall("profile needs gravity and three equal lists")); };
            if values.len() % 3 != 0 { return Err(Fault::BadCall("profile needs gravity and three equal lists")); }
            let n = values.len() / 3;
            let values: Vec<T> = values.iter().copied().map(T::from_f64).collect();
            let (sa, rest) = values.split_at(n);
            let (ct, p) = rest.split_at(n);
            let (mut n2, mut mid) = (vec![T::ZERO; n.saturating_sub(1)], vec![T::ZERO; n.saturating_sub(1)]);
            let inputs = if n < 2 { &["sa", "ct", "p", "n", "grav", "n2", "p_mid"][..] } else { &[] };
            let (sa, ct, p) = if n < 2 { (&[][..], &[][..], &[][..]) } else { (sa, ct, p) };
            ricemath_teos10::$pm::$pf(sa, ct, p, T::from_f64(grav), &mut n2, &mut mid)
                .map_err(|e| Fault::Core(fault_of(&e, inputs)))?;
            out.extend(n2.into_iter().chain(mid).map(Float::to_f64));
            Ok(())
        }
        #[cfg(test)]
        fn scalar_bits<T: Float>() {
            for second in [false, true] {
                $(
                    $(let $order = 0;)*
                    $(let $arg = tests::sample(stringify!($function), stringify!($arg), second);)+
                    assert_eq!(FUNCTION_NAMES[$number].to_bytes(), $name.to_bytes());
                    let args = [$(f64::from($order),)* $($arg),+];
                    let expected = ricemath_teos10::$module::$function($($order,)* $(T::from_f64($arg)),+).unwrap();
                    let mut out = vec![123.0];
                    call::<T>($number, &args, &mut out).unwrap();
                    assert_eq!(out.len(), 1);
                    assert_eq!(out[0].to_bits(), expected.to_f64().to_bits(), stringify!($function));
                )+
            }
        }
        #[cfg(test)]
        fn array_bits<T: Float>() {
            for second in [false, true] {
                $(
                    $(let $aarg = tests::sample(stringify!($afn), stringify!($aarg), second);)+
                    assert_eq!(FUNCTION_NAMES[$an].to_bytes(), $aname.to_bytes());
                    let args = [$($aarg),+];
                    let expected = ricemath_teos10::$amod::$afn($(T::from_f64($aarg)),+).unwrap();
                    let mut out = vec![123.0];
                    call::<T>($an, &args, &mut out).unwrap();
                    assert_eq!(
                        out.iter().map(|item| item.to_bits()).collect::<Vec<_>>(),
                        expected.items().iter().map(|item| item.to_f64().to_bits()).collect::<Vec<_>>(),
                        stringify!($afn),
                    );
                )+
            }
        }
    };
}
#[rustfmt::skip]
table! {
    0, c"sr_from_sp", salinity::sr_from_sp, [], [sp];
    1, c"sp_from_sr", salinity::sp_from_sr, [], [sr];
    2, c"sa_from_sp", salinity::sa_from_sp, [], [sp, delta_sa];
    3, c"sp_from_sa", salinity::sp_from_sa, [], [sa, delta_sa];
    4, c"pt_from_t", potential::pt_from_t, [], [sa, t, p, p_ref];
    5, c"pt0_from_t", potential::pt0_from_t, [], [sa, t, p];
    6, c"rho_t", density::rho_t, [], [sa, t, p];
    7, c"specvol_t", density::specvol_t, [], [sa, t, p];
    8, c"alpha_wrt_t", density::alpha_wrt_t, [], [sa, t, p];
    9, c"beta_const_t", density::beta_const_t, [], [sa, t, p];
    10, c"kappa_t", density::kappa_t, [], [sa, t, p];
    11, c"kappa_const_t", density::kappa_const_t, [], [sa, t, p];
    12, c"sound_speed_t", density::sound_speed_t, [], [sa, t, p];
    13, c"gibbs", gibbs::gibbs, [ns, nt, np], [sa, t, p];
    14, c"pot_enthalpy_from_pt", conservative::pot_enthalpy_from_pt, [], [sa, pt];
    15, c"ct_from_pt", conservative::ct_from_pt, [], [sa, pt];
    16, c"pt_from_ct", conservative::pt_from_ct, [], [sa, ct];
    17, c"ct_from_t", conservative::ct_from_t, [], [sa, t, p];
    18, c"t_from_ct", conservative::t_from_ct, [], [sa, ct, p];
    19, c"rho", ct_props::rho, [], [sa, ct, p];
    20, c"specvol", ct_props::specvol, [], [sa, ct, p];
    21, c"alpha", ct_props::alpha, [], [sa, ct, p];
    22, c"beta", ct_props::beta, [], [sa, ct, p];
    23, c"sound_speed", ct_props::sound_speed, [], [sa, ct, p];
    24, c"sigma0", ct_props::sigma0, [], [sa, ct];
    25, c"entropy_t", energy::entropy_t, [], [sa, t, p];
    26, c"enthalpy_t", energy::enthalpy_t, [], [sa, t, p];
    27, c"internal_energy_t", energy::internal_energy_t, [], [sa, t, p];
    28, c"cp_t", energy::cp_t, [], [sa, t, p];
    29, c"chem_potential_water_t", chemical::chem_potential_water_t, [], [sa, t, p];
    30, c"chem_potential_relative_t", chemical::chem_potential_relative_t, [], [sa, t, p];
    31, c"dilution_coefficient_t", chemical::dilution_coefficient_t, [], [sa, t, p];
    32, c"t_freezing", freezing::t_freezing, [], [sa, p];
    33, c"ct_freezing", freezing::ct_freezing, [], [sa, p];
    34, c"rho_ice", ice::rho_ice, [], [t, p];
    35, c"n_squared", stability::n_squared, [], [sa1, ct1, p1, sa2, ct2, p2, grav];
    36, c"gibbs_ice", ice::gibbs_ice, [nt, np], [t, p];
    69, c"coriolis", geostrophy::coriolis, [], [lat];
    70, c"geostrophic_velocity", geostrophy::geostrophic_velocity, [], [strf_a, strf_b, distance, lat];
    38, c"entropy_ice", ice::entropy_ice, [], [t, p];
    39, c"enthalpy_ice", ice::enthalpy_ice, [], [t, p];
    40, c"internal_energy_ice", ice::internal_energy_ice, [], [t, p];
    41, c"cp_ice", ice::cp_ice, [], [t, p];
    42, c"specvol_ice", ice::specvol_ice, [], [t, p];
    43, c"alpha_wrt_t_ice", ice::alpha_wrt_t_ice, [], [t, p];
    44, c"kappa_t_ice", ice::kappa_t_ice, [], [t, p];
    45, c"pt0_from_t_ice", ice::pt0_from_t_ice, [], [t, p];
    46, c"kappa_ice", ice::kappa_ice, [], [t, p];
    47, c"sound_speed_ice", ice::sound_speed_ice, [], [t, p];
    48, c"adiabatic_lapse_rate_ice", ice::adiabatic_lapse_rate_ice, [], [t, p];
    49, c"pressure_coefficient_ice", ice::pressure_coefficient_ice, [], [t, p];
    50, c"helmholtz_energy_ice", ice::helmholtz_energy_ice, [], [t, p];
    51, c"chem_potential_water_ice", ice::chem_potential_water_ice, [], [t, p];
    52, c"pt_from_t_ice", ice::pt_from_t_ice, [], [t, p, p_ref];
    53, c"t_from_pt0_ice", ice::t_from_pt0_ice, [], [pt0, p];
    54, c"entropy_from_pt", conservative::entropy_from_pt, [], [sa, pt];
    55, c"pt_from_entropy", conservative::pt_from_entropy, [], [sa, entropy];
    56, c"entropy_from_ct", conservative::entropy_from_ct, [], [sa, ct];
    57, c"ct_from_entropy", conservative::ct_from_entropy, [], [sa, entropy];
    58, c"ct_from_enthalpy", conservative::ct_from_enthalpy, [], [sa, h, p];
    59, c"sigma1", ct_props::sigma1, [], [sa, ct];
    60, c"sigma2", ct_props::sigma2, [], [sa, ct];
    61, c"sigma3", ct_props::sigma3, [], [sa, ct];
    62, c"sigma4", ct_props::sigma4, [], [sa, ct];
    73, c"alpha_on_beta", ct_props::alpha_on_beta, [], [sa, ct, p];
    74, c"ct_freezing_air", freezing_air::ct_freezing_air, [], [sa, p, saturation_fraction];
    75, c"ct_maxdensity", ct_props::ct_maxdensity, [], [sa, p];
    76, c"dynamic_enthalpy", ct_props::dynamic_enthalpy, [], [sa, ct, p];
    77, c"latentheat_melting", freezing::latentheat_melting, [], [sa, p];
    78, c"melting_ice_equilibrium_sa_ct_ratio", freezing::melting_ice_equilibrium_sa_ct_ratio, [], [sa, p];
    79, c"melting_ice_sa_ct_ratio", freezing::melting_ice_sa_ct_ratio, [], [sa, ct, p, t_ih];
    80, c"pot_enthalpy_ice_freezing", freezing::pot_enthalpy_ice_freezing, [], [sa, p];
    81, c"pressure_freezing_ct", freezing::pressure_freezing_ct, [], [sa, ct];
    82, c"sa_freezing_from_ct", freezing::sa_freezing_from_ct, [], [ct, p];
    83, c"sa_freezing_from_t", freezing::sa_freezing_from_t, [], [t, p];
    84, c"sa_from_rho", ct_props::sa_from_rho, [], [rho, ct, p];
    85, c"specvol_anom_standard", ct_props::specvol_anom_standard, [], [sa, ct, p];
    86, c"stability_ratio", stability::stability_ratio, [], [sa1, ct1, p1, sa2, ct2, p2];
    87, c"t_freezing_air", freezing_air::t_freezing_air, [], [sa, p, saturation_fraction];
    88, c"t_freezing_dp", freezing::t_freezing_dp, [], [sa, p];
    89, c"t_freezing_dsa", freezing::t_freezing_dsa, [], [sa, p];
    90, c"turner_angle", stability::turner_angle, [], [sa1, ct1, p1, sa2, ct2, p2];
    @array
    91, c"ct_freezing_first_derivatives", freezing::ct_freezing_first_derivatives, [sa, p];
    92, c"melting_ice_into_seawater", freezing::melting_ice_into_seawater, [sa, ct, p, w_ih, t_ih];
    63, c"ct_first_derivatives", conservative::ct_first_derivatives, [sa, pt];
    64, c"ct_first_derivatives_wrt_t", conservative::ct_first_derivatives_wrt_t, [sa, t, p];
    65, c"pt_first_derivatives", conservative::pt_first_derivatives, [sa, ct];
    66, c"frazil_ratios_adiabatic", frazil::frazil_ratios_adiabatic, [sa, p, w_ih];
    67, c"frazil_properties", frazil::frazil_properties, [sa_bulk, h_bulk, p];
    68, c"frazil_properties_potential", frazil::frazil_properties_potential, [sa_bulk, h_pot_bulk, p];
    @strf
    71, c"geo_strf_dyn_height_trapz", geostrophy::geo_strf_dyn_height_trapz;
    72, c"geo_strf_montgomery_trapz", geostrophy::geo_strf_montgomery_trapz;
    @profile c"n_squared_profile", stability::n_squared_profile;
}
/// The core signature of a streamfunction.
type Strf<T> = fn(&[T], &[T], &[T], T, &mut [T]) -> Result<(), ricemath_teos10::Error>;
/// Streamfunction of a profile: arguments are `p_ref` and then the lists `sa`, `ct`, `p`.
fn strf<T: Float>(function: Strf<T>, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    let Some((&p_ref, values)) = args.split_first() else {
        return Err(Fault::BadCall(
            "streamfunction needs p_ref and three equal lists",
        ));
    };
    if values.len() % 3 != 0 {
        return Err(Fault::BadCall(
            "streamfunction needs p_ref and three equal lists",
        ));
    }
    let n = values.len() / 3;
    let values: Vec<T> = values.iter().copied().map(T::from_f64).collect();
    let (sa, rest) = values.split_at(n);
    let (ct, p) = rest.split_at(n);
    let mut result = vec![T::ZERO; n];
    function(sa, ct, p, T::from_f64(p_ref), &mut result)
        .map_err(|e| Fault::Core(fault_of(&e, &["sa", "ct", "p", "n", "p_ref", "out"])))?;
    out.extend(result.into_iter().map(Float::to_f64));
    Ok(())
}
#[rustfmt::skip]
const ZERO_DETAIL: RmTeos10ErrorDetail = RmTeos10ErrorDetail {
    code: 0, set: 0, expected: 0, found: 0, index: 0, expected_value: 0.0,
    found_value: 0.0, field: [0; 32], reason: [0; 128],
};
#[rustfmt::skip]
struct State { args: Vec<f64>, ratio_args: Vec<i64>, out: Vec<f64>, text: Vec<u8>, detail: RmTeos10ErrorDetail }
std::thread_local! {
    static STATE: RefCell<State> = const { RefCell::new(State { args: Vec::new(), ratio_args: Vec::new(), out: Vec::new(), text: Vec::new(), detail: ZERO_DETAIL }) };
}
fn args_ptr(count: u32) -> *mut f64 {
    STATE.with(|state| {
        let mut state = state.borrow_mut();
        state.args.clear();
        state.args.resize(count as usize, 0.0);
        state.args.as_mut_ptr()
    })
}
fn ratio_args_ptr(count: u32) -> *mut i64 {
    STATE.with(|state| {
        let mut state = state.borrow_mut();
        state.ratio_args.clear();
        state.ratio_args.resize(count as usize, 0);
        state.ratio_args.as_mut_ptr()
    })
}
fn decode_ratio_args(raw: &[i64]) -> Result<Vec<f64>, Fault> {
    let chunks = raw.chunks_exact(3);
    if !chunks.remainder().is_empty() {
        return Err(Fault::BadCall("malformed ratio arguments"));
    }
    let mut out = Vec::with_capacity(chunks.len());
    for chunk in chunks {
        let [tag, a, b] = *chunk else {
            return Err(Fault::BadCall("malformed ratio arguments"));
        };
        let value = match tag {
            0 => ExactNumber::to_f64(a),
            1 => ExactNumber::to_f64((a, b)),
            2 => {
                if !(0..=255).contains(&a) {
                    return Err(Fault::BadCall("orders must be whole numbers from 0 to 255"));
                }
                u32::try_from(a).ok().map(f64::from)
            }
            _ => return Err(Fault::BadCall("unknown ratio argument tag")),
        };
        let Some(v) = value else {
            let err = ricemath_teos10::Error::InvalidInput {
                name: "input",
                reason: "must be an integer that `f64` holds, or a ratio with a denominator other than 0",
            };
            return Err(Fault::Core(fault_of(&err, &[])));
        };
        out.push(v);
    }
    Ok(out)
}
fn run_ratio(function: u32) -> i32 {
    STATE.with(|state| {
        let mut state = state.borrow_mut();
        let State {
            ratio_args,
            out,
            detail,
            ..
        } = &mut *state;
        out.clear();
        let result =
            decode_ratio_args(ratio_args).and_then(|args| call::<f64>(function, &args, out));
        *detail = match result {
            Ok(()) => ZERO_DETAIL,
            Err(Fault::Core(fault)) => fault.detail(),
            Err(Fault::BadCall(reason)) => bad_detail(reason),
        };
        detail.code
    })
}
fn bad_detail(reason: &str) -> RmTeos10ErrorDetail {
    let mut detail = ZERO_DETAIL;
    detail.code = RM_TEOS10_WASM_BAD_CALL;
    for (slot, byte) in detail.reason.iter_mut().take(127).zip(reason.bytes()) {
        *slot = c_char::from_ne_bytes([byte]);
    }
    detail
}
fn run<T: Float>(function: u32) -> i32 {
    STATE.with(|state| {
        let mut state = state.borrow_mut();
        let State {
            args, out, detail, ..
        } = &mut *state;
        *detail = match call::<T>(function, args, out) {
            Ok(()) => ZERO_DETAIL,
            Err(Fault::Core(fault)) => fault.detail(),
            Err(Fault::BadCall(reason)) => bad_detail(reason),
        };
        detail.code
    })
}
fn run_uncertain<T: Float>(function: u32) -> i32 {
    STATE.with(|state| {
        let mut state = state.borrow_mut();
        let State {
            args,
            out,
            text,
            detail,
            ..
        } = &mut *state;
        out.clear();
        text.clear();
        let result = match FUNCTION_NAMES
            .get(function as usize)
            .and_then(|n| n.to_str().ok())
        {
            Some(name) => call_uncertain::<T>(name, args, out, text),
            None => Err(Fault::BadCall("unknown function number")),
        };
        *detail = match result {
            Ok(()) => ZERO_DETAIL,
            Err(Fault::Core(fault)) => fault.detail(),
            Err(Fault::BadCall(reason)) => bad_detail(reason),
        };
        if detail.code != 0 {
            out.clear();
            text.clear();
        }
        detail.code
    })
}
/// The columns, result column and row statuses of the last bulk call.
#[derive(Default)]
struct Bulk {
    input: Vec<f64>,
    out: Vec<f64>,
    status: Vec<i32>,
}
std::thread_local! {
    static BULK: RefCell<Bulk> = RefCell::new(Bulk::default());
}
fn bulk_args(count: u32) -> *mut f64 {
    BULK.with(|b| {
        let mut b = b.borrow_mut();
        b.input.clear();
        b.input.resize(count as usize, 0.0);
        b.input.as_mut_ptr()
    })
}
/// The number of inputs of the bulk function of the numbered function, or -1 if it has none.
fn bulk_inputs(function: u32) -> i32 {
    bulk_entry(function).map_or(-1, |(_, n)| i32::try_from(n).unwrap_or(-1))
}
fn bulk_entry(function: u32) -> Option<(u32, usize)> {
    let name = FUNCTION_NAMES.get(function as usize)?.to_str().ok()?;
    let id = ricemath_teos10::bulk::function_id(name)?;
    Some((id, ricemath_teos10::bulk::function_info(id)?.inputs.len()))
}
/// Runs the bulk call: the argument list holds the input columns one after the other; bit `k` of
/// `constants` marks column `k` as one value for every row. The loop is here, in the module.
fn bulk_call(function: u32, rows: u32, constants: u32) -> i32 {
    use ricemath_teos10::bulk::{self, BulkError};
    let Some((id, n)) = bulk_entry(function) else {
        return 7;
    };
    let rows = rows as usize;
    BULK.with(|b| {
        let mut b = b.borrow_mut();
        let Bulk { input, out, status } = &mut *b;
        let Some(columns) = split_columns(input, n, rows, constants) else {
            return RM_TEOS10_WASM_BAD_CALL;
        };
        out.clear();
        out.resize(rows, f64::NAN);
        status.clear();
        status.resize(rows, 0);
        match bulk::call_batch(id, &columns, &mut [out.as_mut_slice()], status) {
            Ok(()) => 0,
            Err(BulkError::UnknownFunction) => 7,
            Err(BulkError::InputCount { .. }) => 8,
            Err(BulkError::OutputCount { .. }) => 9,
            Err(_) => RM_TEOS10_WASM_BAD_CALL,
        }
    })
}
/// Cuts the input list into `n` columns: a column of the bits of `constants` has one value.
fn split_columns(input: &[f64], n: usize, rows: usize, constants: u32) -> Option<Vec<&[f64]>> {
    let mut rest = input;
    let mut columns: Vec<&[f64]> = Vec::with_capacity(n);
    for k in 0..n {
        let len = if constants >> k & 1 == 1 { 1 } else { rows };
        if rest.len() < len {
            return None;
        }
        let (column, tail) = rest.split_at(len);
        columns.push(column);
        rest = tail;
    }
    rest.is_empty().then_some(columns)
}
fn address<T>(ptr: *const T) -> u32 {
    u32::try_from(ptr as usize).unwrap_or(0)
}
fn kind_name(code: i32) -> *const c_char {
    if code & 255 == RM_TEOS10_WASM_BAD_CALL {
        c"bad_call".as_ptr()
    } else {
        ricemath_teos10_capi::rm_teos10_error_kind_name(code)
    }
}
macro_rules! exports {
    ($( $doc:literal, $name:ident($($arg:ident: $ty:ty),*) -> $ret:ty, $body:expr; )+) => {$(
        #[doc = $doc]
        // SAFETY: these unique ABI symbols take only numbers and never dereference caller pointers.
        #[unsafe(no_mangle)]
        pub extern "C" fn $name($($arg: $ty),*) -> $ret { $body }
    )+};
}
#[rustfmt::skip]
exports! {
    "Resizes and zeros the f64 argument list, returning its linear-memory address.", rm_teos10_wasm_args(count: u32) -> u32, address(args_ptr(count));
    "Resizes and zeros the i64 ratio argument list (triples of tag, num, den), returning its address.", rm_teos10_wasm_ratio_args(count: u32) -> u32, address(ratio_args_ptr(count));
    "Runs a numbered function in f64.", rm_teos10_wasm_call(function: u32) -> i32, run::<f64>(function);
    "Runs a numbered function in f32, returning results as f64.", rm_teos10_wasm_call_f32(function: u32) -> i32, run::<f32>(function);
    "Runs a numbered function on exact integer and ratio inputs, returning f64 results.", rm_teos10_wasm_call_ratio(function: u32) -> i32, run_ratio(function);
    "Runs a numbered function in f64 on measured inputs: orders, values, then standard deviations.", rm_teos10_wasm_call_u(function: u32) -> i32, run_uncertain::<f64>(function);
    "Runs a numbered function in f32 on measured inputs, returning results as f64.", rm_teos10_wasm_call_f32_u(function: u32) -> i32, run_uncertain::<f32>(function);
    "Returns the address of the text of the last uncertain call: input names, then one reason line per output.", rm_teos10_wasm_text_ptr() -> u32, STATE.with(|s| address(s.borrow().text.as_ptr()));
    "Returns the byte length of the text of the last uncertain call.", rm_teos10_wasm_text_len() -> u32, STATE.with(|s| u32::try_from(s.borrow().text.len()).unwrap_or(0));
    "Resizes the bulk input list (columns one after the other), returning its address.", rm_teos10_wasm_bulk_args(count: u32) -> u32, address(bulk_args(count));
    "Runs the bulk call of a numbered function over rows; bit k of constants marks a one-value column. Returns 0, 7, 8, 9 or 100.", rm_teos10_wasm_bulk_call(function: u32, rows: u32, constants: u32) -> i32, bulk_call(function, rows, constants);
    "Returns the number of input columns of the bulk call of a numbered function, or -1.", rm_teos10_wasm_bulk_inputs(function: u32) -> i32, bulk_inputs(function);
    "Returns the address of the result column of the last bulk call.", rm_teos10_wasm_bulk_out_ptr() -> u32, BULK.with(|b| address(b.borrow().out.as_ptr()));
    "Returns the address of the row status codes of the last bulk call.", rm_teos10_wasm_bulk_status_ptr() -> u32, BULK.with(|b| address(b.borrow().status.as_ptr()));
    "Resizes the statistics argument words (first row, histogram edges, limits, group numbers), returning their address.", rm_teos10_wasm_stats_args(count: u32) -> u32, address(bulk_stats::args_ptr(count));
    "Runs the bulk call with statistics; store 1 keeps the result column. Returns 0, 7, 8, 9, 12 or 100.", rm_teos10_wasm_bulk_call_stats(function: u32, rows: u32, constants: u32, store: u32, limits: u32, bins: u32, groups: u32) -> i32, bulk_stats::call(function, rows, constants, store, [limits, bins, groups]);
    "Returns the address of the result words of the last statistics call or merge.", rm_teos10_wasm_stats_out_ptr() -> u32, address(bulk_stats::out_ptr());
    "Returns the number of result words of the last statistics call or merge.", rm_teos10_wasm_stats_out_len() -> u32, bulk_stats::out_len();
    "Resizes the merge words (two statistics results of equal shape), returning their address.", rm_teos10_wasm_stats_merge_args(count: u32) -> u32, address(bulk_stats::merge_ptr(count));
    "Adds the second merge result to the first one into the result words. Returns 0, 11 or 100.", rm_teos10_wasm_stats_merge(limits: u32, bins: u32, groups: u32) -> i32, bulk_stats::merge([limits, bins, groups]);
    "Returns the address of the f64 results of the last call.", rm_teos10_wasm_result_ptr() -> u32, STATE.with(|s| address(s.borrow().out.as_ptr()));
    "Returns the number of f64 results of the last call.", rm_teos10_wasm_result_len() -> u32, STATE.with(|s| u32::try_from(s.borrow().out.len()).unwrap_or(0));
    "Returns the address of the 208-byte detail of the last call.", rm_teos10_wasm_detail_ptr() -> u32, STATE.with(|s| address(&raw const s.borrow().detail));
    "Returns the number of thermodynamic functions.", rm_teos10_wasm_function_count() -> u32, u32::try_from(FUNCTION_NAMES.len()).unwrap_or(0);
    "Returns the static NUL-terminated function name, or zero for an unknown number.", rm_teos10_wasm_function_name(function: u32) -> u32, FUNCTION_NAMES.get(function as usize).map_or(0, |name| address(name.as_ptr()));
    "Returns a static NUL-terminated error-kind name.", rm_teos10_wasm_kind_name(code: i32) -> u32, address(kind_name(code));
    "Returns the static NUL-terminated core version.", rm_teos10_wasm_version() -> u32, address(ricemath_teos10_capi::rm_teos10_version());
}
#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use super::*;
    use core::ffi::CStr;
    pub(super) fn sample(function: &str, name: &str, second: bool) -> f64 {
        let shift = f64::from(u8::from(second));
        match (function, name) {
            ("pressure_freezing_ct", "ct") => return -2.6 - shift * 0.1,
            ("sa_freezing_from_ct", "ct") => return -1.2 - shift * 0.1,
            ("stability_ratio" | "turner_angle", "sa2") => return 35.4 + shift,
            ("sa_freezing_from_t", "t") => return -2.0 - shift * 0.1,
            ("ct_maxdensity", "sa") => return 10.0 + shift,
            (_, "saturation_fraction") => return 0.5 - shift * 0.2,
            (_, "t_ih") => return -10.0 - shift,
            (_, "rho") => return 1032.0 + shift,
            _ => {}
        }
        match name {
            "sa" | "sa1" | "sa2" | "sp" | "sr" | "sa_bulk" => 35.165_04 + shift,
            "t" | "ct" | "ct1" | "ct2" | "pt" => -1.123_456 + shift,
            "p2" => 1100.123 + shift,
            "p" | "p1" => 1000.123 + shift,
            "grav" => 9.812_345 + shift,
            "h_bulk" | "h_pot_bulk" => -20_000.0 + shift,
            "w_ih" => 0.01 + shift * 0.01,
            "lat" => 30.0 + shift,
            "distance" | "h" => 50_000.0 + shift,
            "entropy" => 150.0 + shift,
            _ => 0.123_456 + shift,
        }
    }
    #[test]
    fn all_core_bits() {
        scalar_bits::<f64>(); scalar_bits::<f32>();
        array_bits::<f64>(); array_bits::<f32>();
        for second in [false, true] {
            profile_bits::<f64>(second); profile_bits::<f32>(second);
        }
    }
    #[test]
    fn turner_bits_and_errors() {
        let args = [35.123, 35.234, 35.345, -1.123, -1.234, -1.345, 100.123, 200.234, 300.345];
        let values: Vec<f64> = args.to_vec();
        let (mut tu, mut rr, mut mid) = ([0.0; 2], [0.0; 2], [0.0; 2]);
        ricemath_teos10::stability::turner_profile(&values[0..3], &values[3..6], &values[6..9],
            &mut tu, &mut rr, &mut mid).unwrap();
        let mut out = vec![123.0]; call::<f64>(93, &args, &mut out).unwrap();
        assert_eq!(out.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
            tu.into_iter().chain(rr).chain(mid).map(f64::to_bits).collect::<Vec<_>>());
        assert_eq!(FUNCTION_NAMES[93], c"turner_profile");
        execute(93, &[35.0, -1.0, 10.0], 257);
        execute(93, &[35.0, 36.0, -1.0, 10.0], 100);
        execute(93, &[-35.0, 36.0, 1.0, 1.0, 10.0, 20.0], 1);
    }
    fn profile_bits<T: Float>(second: bool) {
        let args = [sample("", "grav", second), 35.123, 35.234, 35.345,
            -1.123, -1.234, -1.345, 100.123, 200.234, 300.345];
        let values: Vec<_> = args.iter().copied().map(T::from_f64).collect();
        let (mut n2, mut mid) = ([T::ZERO; 2], [T::ZERO; 2]);
        ricemath_teos10::stability::n_squared_profile(&values[1..4], &values[4..7],
            &values[7..10], values[0], &mut n2, &mut mid).unwrap();
        let mut out = vec![123.0]; call::<T>(37, &args, &mut out).unwrap();
        assert_eq!(out.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
            n2.into_iter().chain(mid).map(|v| v.to_f64().to_bits()).collect::<Vec<_>>());
    }
    fn execute(function: u32, args: &[f64], code: i32) -> RmTeos10ErrorDetail {
        let _ = args_ptr(u32::try_from(args.len()).unwrap());
        STATE.with(|s| { let mut s = s.borrow_mut(); s.args.copy_from_slice(args); s.out = vec![123.0]; });
        assert_eq!(run::<f64>(function), code);
        STATE.with(|s| { let s = s.borrow(); if code != 0 { assert_eq!(s.out, Vec::<f64>::new()); } s.detail })
    }
    #[test]
    fn errors_and_reset() {
        let e = ricemath_teos10::density::rho_t(-1.0, 10.0, 1000.0).unwrap_err();
        assert_eq!(execute(6, &[-1.0, 10.0, 1000.0], 257), fault_of(&e, &["sa", "t", "p"]).detail());
        let e = ricemath_teos10::gibbs::gibbs(2, 1, 0, 35.0, 10.0, 1000.0).unwrap_err();
        assert_eq!(execute(13, &[2.0, 1.0, 0.0, 35.0, 10.0, 1000.0], 1), fault_of(&e, &["ns", "nt", "np", "sa", "t", "p"]).detail());
        for (f, args) in [(rm_teos10_wasm_function_count(), vec![]), (6, vec![35.0, 10.0]),
            (13, vec![1.5, 0.0, 0.0, 35.0, 10.0, 1000.0]), (37, vec![1.0; 8])] {
            let d = execute(f, &args, 100);
            assert_eq!(d.field, [0; 32]); assert_ne!(d.reason[0], 0);
            let Err(Fault::BadCall(reason)) = call::<f64>(f, &args, &mut Vec::new()) else { panic!("bad call expected") };
            assert_eq!(d, bad_detail(reason));
        }
        for order in [-1.0, 256.0, f64::NAN, f64::INFINITY] {
            execute(13, &[order, 0.0, 0.0, 35.0, 10.0, 1000.0], 100);
        }
        for args in [vec![9.81], vec![9.81, 35.0, 10.0, 100.0]] { execute(37, &args, 257); }
        execute(37, &[9.81, -1.0, 35.0, 10.0, 10.0, 100.0, 200.0], 1);
        assert_eq!(execute(6, &[35.0, 10.0, 1000.0], 0), ZERO_DETAIL);
    }
    #[test]
    fn names_and_metadata() {
        let names: Vec<_> = include_str!("../../capi/src/lib.rs").lines()
            .filter(|line| line.starts_with("export!(") || line.starts_with("export_orders!(") || line.starts_with("export_profile!("))
            .map(|line| line.split_once(", rm_teos10_").unwrap().1.split(',').next().unwrap()).collect();
        assert_eq!(FUNCTION_NAMES[..38].iter().map(|s| s.to_str().unwrap()).collect::<Vec<_>>(), names[..38]);
        assert_eq!(rm_teos10_wasm_function_count(), u32::try_from(FUNCTION_NAMES.len()).unwrap());
        assert_eq!(rm_teos10_wasm_function_name(rm_teos10_wasm_function_count()), 0);
        // SAFETY: kind_name returns a static NUL-terminated string.
        assert_eq!(unsafe { CStr::from_ptr(kind_name(100)) }, c"bad_call");
        assert_eq!(kind_name(257), ricemath_teos10_capi::rm_teos10_error_kind_name(257));
        // SAFETY: the C library returns a static NUL-terminated version string.
        let version = unsafe { CStr::from_ptr(ricemath_teos10_capi::rm_teos10_version()) };
        assert_eq!(version.to_str().unwrap(), ricemath_teos10::VERSION);
        assert_eq!(rm_teos10_wasm_version(), address(version.as_ptr()));
        assert_eq!(size_of::<RmTeos10ErrorDetail>(), 208);
    }
}
