package main;
use 5.020;
use strict;
use warnings;
require Test2::V0;
Test2::V0->import;
require Math::RiceMath::Teos10;

# Given the part 4 API, when loaded, then both precisions are callable.
for my $name (
    qw(rho specvol alpha beta sound_speed sigma0 sigma1 sigma2 sigma3 sigma4
    enthalpy internal_energy kappa alpha_on_beta specvol_anom_standard dynamic_enthalpy
    sa_from_rho ct_maxdensity t_freezing ct_freezing t_freezing_dsa t_freezing_dp
    latentheat_melting sa_freezing_from_t melting_ice_sa_ct_ratio
    melting_ice_equilibrium_sa_ct_ratio melting_ice_into_seawater
    ct_freezing_first_derivatives sa_freezing_from_ct pressure_freezing_ct
    pot_enthalpy_ice_freezing n_squared n_squared_profile turner_angle stability_ratio
    turner_profile grav)
    )
{
    for my $suffix ( q{}, "_f32" ) {
        ok( Math::RiceMath::Teos10->can("$name$suffix"), "$name$suffix exists" );
    }
}
done_testing();
1;
