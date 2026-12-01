//! Root exports match module calls bit for bit for both float types.
use ricemath_teos10::{Error, Float};

fn same<T: Float>(root: Result<T, Error>, module: Result<T, Error>) {
    assert_eq!(
        root.unwrap().to_f64().to_bits(),
        module.unwrap().to_f64().to_bits()
    );
}

fn scalar_exports<T: Float>() {
    let (sa, t, p) = (T::from_f64(35.0), T::from_f64(10.0), T::from_f64(1000.0));
    macro_rules! check {
        ($module:ident, [$($name:ident),+], $args:tt) => {
            $(same(ricemath_teos10::$name $args,
                ricemath_teos10::$module::$name $args);)+
        };
    }
    check!(
        density,
        [
            rho_t,
            specvol_t,
            alpha_wrt_t,
            beta_const_t,
            kappa_t,
            kappa_const_t,
            sound_speed_t
        ],
        (sa, t, p)
    );
    check!(
        energy,
        [entropy_t, enthalpy_t, internal_energy_t, cp_t],
        (sa, t, p)
    );
    check!(
        conservative,
        [pot_enthalpy_from_pt, ct_from_pt, pt_from_ct],
        (sa, t)
    );
    check!(conservative, [ct_from_t, t_from_ct], (sa, t, p));
    check!(salinity, [sr_from_sp, sp_from_sr], (sa));
    check!(salinity, [sa_from_sp, sp_from_sa], (sa, T::from_f64(0.1)));
    check!(
        chemical,
        [
            chem_potential_water_t,
            chem_potential_relative_t,
            dilution_coefficient_t
        ],
        (sa, t, p)
    );
    check!(ice, [gibbs_ice], (0, 0, T::from_f64(-2.0), p));
    check!(ice, [rho_ice], (T::from_f64(-2.0), p));
    check!(
        ct_props,
        [rho, specvol, alpha, beta, sound_speed],
        (sa, t, p)
    );
    check!(ct_props, [sigma0], (sa, t));
    check!(freezing, [t_freezing, ct_freezing], (sa, p));
    check!(
        stability,
        [n_squared],
        (sa, t, T::ZERO, sa, T::from_f64(5.0), p, T::from_f64(9.81))
    );
}

fn profile_export<T: Float>() {
    let sa = [T::from_f64(35.0); 3];
    let ct = [10.0, 5.0, 2.0].map(T::from_f64);
    let p = [0.0, 1000.0, 2000.0].map(T::from_f64);
    let (mut root, mut module, mut root_mid, mut module_mid) =
        ([T::NAN; 2], [T::NAN; 2], [T::NAN; 2], [T::NAN; 2]);
    let grav = T::from_f64(9.81);
    ricemath_teos10::n_squared_profile(&sa, &ct, &p, grav, &mut root, &mut root_mid).unwrap();
    ricemath_teos10::stability::n_squared_profile(&sa, &ct, &p, grav, &mut module, &mut module_mid)
        .unwrap();
    for (a, b) in root
        .into_iter()
        .chain(root_mid)
        .zip(module.into_iter().chain(module_mid))
    {
        same(Ok(a), Ok(b));
    }
}

#[test]
fn root_matches_module_bits() {
    scalar_exports::<f64>();
    scalar_exports::<f32>();
    profile_export::<f64>();
    profile_export::<f32>();
}
