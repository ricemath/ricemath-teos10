package Math::RiceMath::Teos10;

use 5.020;
use strict;
use warnings;
use Carp                          qw(croak);
use Exporter                      qw(import);
use Math::RiceMath::Teos10::Error ();
use Math::RiceMath::Teos10::FFI   ();

our $VERSION   = '0.1.0';
our @EXPORT_OK = ();

# One line for each function: Rust name, then the argument names of the Rust function.
# The C name is rm_teos10_<name>; the f32 twin adds the suffix _f32.
my @TABLE = (
    [ 'rho',                                 qw(sa ct p) ],
    [ 'specvol',                             qw(sa ct p) ],
    [ 'alpha',                               qw(sa ct p) ],
    [ 'beta',                                qw(sa ct p) ],
    [ 'sound_speed',                         qw(sa ct p) ],
    [ 'sigma0',                              qw(sa ct) ],
    [ 'sigma1',                              qw(sa ct) ],
    [ 'sigma2',                              qw(sa ct) ],
    [ 'sigma3',                              qw(sa ct) ],
    [ 'sigma4',                              qw(sa ct) ],
    [ 'enthalpy',                            qw(sa ct p) ],
    [ 'internal_energy',                     qw(sa ct p) ],
    [ 'kappa',                               qw(sa ct p) ],
    [ 'alpha_on_beta',                       qw(sa ct p) ],
    [ 'specvol_anom_standard',               qw(sa ct p) ],
    [ 'dynamic_enthalpy',                    qw(sa ct p) ],
    [ 'sa_from_rho',                         qw(rho ct p) ],
    [ 'ct_maxdensity',                       qw(sa p) ],
    [ 't_freezing',                          qw(sa p) ],
    [ 'ct_freezing',                         qw(sa p) ],
    [ 't_freezing_dsa',                      qw(sa p) ],
    [ 't_freezing_dp',                       qw(sa p) ],
    [ 'latentheat_melting',                  qw(sa p) ],
    [ 'sa_freezing_from_t',                  qw(t p) ],
    [ 'melting_ice_sa_ct_ratio',             qw(sa ct p t_ih) ],
    [ 'melting_ice_equilibrium_sa_ct_ratio', qw(sa p) ],
    [ 'melting_ice_into_seawater',           qw(sa ct p w_ih t_ih) ],
    [ 'ct_freezing_first_derivatives',       qw(sa p) ],
    [ 'sa_freezing_from_ct',                 qw(ct p) ],
    [ 'pressure_freezing_ct',                qw(sa ct) ],
    [ 'pot_enthalpy_ice_freezing',           qw(sa p) ],
    [ 'n_squared',                           qw(sa1 ct1 p1 sa2 ct2 p2 grav) ],
    [ 'n_squared_profile',                   qw(sa ct p grav n2 p_mid) ],
    [ 'turner_angle',                        qw(sa1 ct1 p1 sa2 ct2 p2) ],
    [ 'stability_ratio',                     qw(sa1 ct1 p1 sa2 ct2 p2) ],
    [ 'turner_profile',                      qw(sa ct p tu rsubrho p_mid) ],
    [ 'grav',                                qw(lat z) ],

    [ 'pt_from_t',  qw(sa t p p_ref) ],
    [ 'pt0_from_t', qw(sa t p) ],
    [ 'sr_from_sp', qw(sp) ],
    [ 'sp_from_sr', qw(sr) ],
    [ 'sa_from_sp', qw(sp delta_sa) ],
    [ 'sp_from_sa', qw(sa delta_sa) ],
    (   map { [ $_, qw(sa pt) ] }
            qw(entropy_from_pt pot_enthalpy_from_pt ct_from_pt ct_first_derivatives)
    ),
    ( map { [ $_, qw(sa ct) ] } qw(entropy_from_ct pt_from_ct pt_first_derivatives) ),
    ( map { [ $_, qw(sa entropy) ] } qw(pt_from_entropy ct_from_entropy) ),
    [ 'ct_from_t',                  qw(sa t p) ],
    [ 't_from_ct',                  qw(sa ct p) ],
    [ 'ct_first_derivatives_wrt_t', qw(sa t p) ],
    [ 'ct_from_enthalpy',           qw(sa h p) ],
    [ 'gibbs',                      qw(ns nt np sa t p) ],
    [ 'gibbs_ice',                  qw(nt np t p) ],
    [ 'pt_from_t_ice',              qw(t p p_ref) ],
    [ 't_from_pt0_ice',             qw(pt0 p) ],
    (   map { [ $_, qw(sa t p) ] }
            qw(chem_potential_water_t chem_potential_relative_t dilution_coefficient_t
            rho_t specvol_t alpha_wrt_t beta_const_t kappa_t kappa_const_t sound_speed_t
            entropy_t enthalpy_t internal_energy_t cp_t)
    ),
    (   map { [ $_, qw(t p) ] }
            qw(rho_ice entropy_ice enthalpy_ice internal_energy_ice cp_ice specvol_ice
            alpha_wrt_t_ice kappa_t_ice pt0_from_t_ice kappa_ice sound_speed_ice
            adiabatic_lapse_rate_ice pressure_coefficient_ice helmholtz_energy_ice
            chem_potential_water_ice)
    ),
);

my %OUTPUTS = (
    melting_ice_into_seawater     => 2,
    ct_freezing_first_derivatives => 2,
    ct_first_derivatives          => 2,
    ct_first_derivatives_wrt_t    => 3,
    pt_first_derivatives          => 2
);

my %ORDER = map { $_ => 1 } qw(ns nt np);

sub _make_sub {
    my ( $name, $suffix, $args ) = @_;
    return Math::RiceMath::Teos10::FFI::profile_sub( $name, $suffix ) if $name =~ /_profile\z/xms;
    my $float   = $suffix ? 'float' : 'double';
    my @types   = map { $ORDER{$_} ? 'uint32' : $float } @{$args};
    my $count   = scalar @types;
    my $outputs = $OUTPUTS{$name} // 1;
    my $call;
    return sub {
        croak "$name$suffix needs $count arguments (@{$args})" if @_ != $count;
        $call //= Math::RiceMath::Teos10::FFI::bind_function( "rm_teos10_$name$suffix",
            \@types, $float, $outputs );
        my $detail = Math::RiceMath::Teos10::FFI::new_detail();
        my $out    = $outputs == 1 ? undef : [ (0) x $outputs ];
        Math::RiceMath::Teos10::FFI::check( $call->( @_, $outputs == 1 ? \$out : $out, $detail ),
            $detail );
        return $out;
    };
}

for my $row (@TABLE) {
    my ( $name, @args ) = @{$row};
    for my $suffix ( q{}, '_f32' ) {
        no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- install subs from the table
        *{ __PACKAGE__ . "::$name$suffix" } = _make_sub( $name, $suffix, \@args );
        push @EXPORT_OK, "$name$suffix";
    }
}

1;

__END__

=head1 NAME

Math::RiceMath::Teos10 - TEOS-10 seawater thermodynamics through the RiceMath C library

=head1 SYNOPSIS

    use Math::RiceMath::Teos10 qw(rho_t);
    my $rho = rho_t( 35.16504, 10, 1000 );

=head1 DESCRIPTION

Binds the RiceMath TEOS-10 C library with FFI::Platypus 2.x. Arguments follow the
Rust functions: C<sa> in g/kg, C<t> and C<pt0> in degrees C, C<p> and C<p_ref> in
dbar, and the orders C<ns>, C<nt>, C<np> as integers. Scalar functions return one
number; derivative functions return an array reference in Rust result order. Nothing is exported by default. See L<Math::RiceMath::Teos10::FFI>.

=head1 FUNCTIONS

Each function has an f32 twin with the suffix C<_f32> and the same arguments.

=over 4

=item gibbs and functions of sa, t and p

C<gibbs( ns, nt, np, sa, t, p )>, C<chem_potential_water_t( sa, t, p )>, C<chem_potential_relative_t( sa, t, p )>,
C<dilution_coefficient_t( sa, t, p )>, C<rho_t( sa, t, p )>, C<specvol_t( sa, t, p )>,
C<alpha_wrt_t( sa, t, p )>, C<beta_const_t( sa, t, p )>, C<kappa_t( sa, t, p )>,
C<kappa_const_t( sa, t, p )>, C<sound_speed_t( sa, t, p )>, C<entropy_t( sa, t, p )>,
C<enthalpy_t( sa, t, p )>, C<internal_energy_t( sa, t, p )>, C<cp_t( sa, t, p )>

=item ice functions

C<gibbs_ice( nt, np, t, p )>, C<rho_ice( t, p )>, C<entropy_ice( t, p )>,
C<enthalpy_ice( t, p )>, C<cp_ice( t, p )>, C<internal_energy_ice( t, p )>,
C<specvol_ice( t, p )>, C<alpha_wrt_t_ice( t, p )>, C<kappa_t_ice( t, p )>,
C<pt0_from_t_ice( t, p )>, C<kappa_ice( t, p )>, C<sound_speed_ice( t, p )>,
C<adiabatic_lapse_rate_ice( t, p )>, C<pressure_coefficient_ice( t, p )>,
C<helmholtz_energy_ice( t, p )>, C<chem_potential_water_ice( t, p )>,
C<pt_from_t_ice( t, p, p_ref )>, C<t_from_pt0_ice( pt0, p )>

=item potential and salinity functions

C<pt_from_t( sa, t, p, p_ref )>, C<pt0_from_t( sa, t, p )>,
C<sr_from_sp( sp )>, C<sp_from_sr( sr )>, C<sa_from_sp( sp, delta_sa )>,
C<sp_from_sa( sa, delta_sa )>. Salinities are in g/kg except dimensionless C<sp>.

=item Conservative Temperature functions

C<entropy_from_pt( sa, pt )>, C<pt_from_entropy( sa, entropy )>,
C<entropy_from_ct( sa, ct )>, C<ct_from_entropy( sa, entropy )>,
C<pot_enthalpy_from_pt( sa, pt )>, C<ct_from_pt( sa, pt )>, C<pt_from_ct( sa, ct )>,
C<ct_from_t( sa, t, p )>, C<t_from_ct( sa, ct, p )>, C<ct_from_enthalpy( sa, h, p )>.
Entropy is in J/(kg K); enthalpy C<h> and potential enthalpy are in J/kg.

C<ct_first_derivatives( sa, pt )> returns C<[CT_SA, CT_pt]>;
C<ct_first_derivatives_wrt_t( sa, t, p )> returns C<[CT_SA, CT_t, CT_p]>;
C<pt_first_derivatives( sa, ct )> returns C<[pt_SA, pt_CT]>.
These array references contain derivatives per g/kg, K, and (for C<CT_p>) Pa.
The C<_f32> twins return array references in the same order.


=item CT properties, freezing and stability

C<rho( sa, ct, p )>
C<specvol( sa, ct, p )>
C<alpha( sa, ct, p )>
C<beta( sa, ct, p )>
C<sound_speed( sa, ct, p )>
C<sigma0( sa, ct )>
C<sigma1( sa, ct )>
C<sigma2( sa, ct )>
C<sigma3( sa, ct )>
C<sigma4( sa, ct )>
C<enthalpy( sa, ct, p )>
C<internal_energy( sa, ct, p )>
C<kappa( sa, ct, p )>
C<alpha_on_beta( sa, ct, p )>
C<specvol_anom_standard( sa, ct, p )>
C<dynamic_enthalpy( sa, ct, p )>
C<sa_from_rho( rho, ct, p )>
C<ct_maxdensity( sa, p )>
C<t_freezing( sa, p )>
C<ct_freezing( sa, p )>
C<t_freezing_dsa( sa, p )>
C<t_freezing_dp( sa, p )>
C<latentheat_melting( sa, p )>
C<sa_freezing_from_t( t, p )>
C<melting_ice_sa_ct_ratio( sa, ct, p, t_ih )>
C<melting_ice_equilibrium_sa_ct_ratio( sa, p )>
C<melting_ice_into_seawater( sa, ct, p, w_ih, t_ih )>
C<ct_freezing_first_derivatives( sa, p )>
C<sa_freezing_from_ct( ct, p )>
C<pressure_freezing_ct( sa, ct )>
C<pot_enthalpy_ice_freezing( sa, p )>
C<n_squared( sa1, ct1, p1, sa2, ct2, p2, grav )>
C<n_squared_profile( sa, ct, p, grav, n2, p_mid )>
C<turner_angle( sa1, ct1, p1, sa2, ct2, p2 )>
C<stability_ratio( sa1, ct1, p1, sa2, ct2, p2 )>
C<turner_profile( sa, ct, p, tu, rsubrho, p_mid )>
C<grav( lat, z )>

Scalar results use Rust units. C<melting_ice_into_seawater> returns C<[sa_f, ct_f]>;
C<ct_freezing_first_derivatives> returns C<[CT_SA, CT_p]> (per g/kg and Pa).
Profiles accept array references in Rust argument order, fill the output arrays,
and return undef. Inputs have equal length, at least two; outputs have one fewer
element. Earlier results remain written if a later pair fails.

=back

=head1 ERRORS

A non-zero C status throws an object of a subclass of L<Math::RiceMath::Teos10::Error>
with the fields of the C detail. A missing library file throws
C<Math::RiceMath::Teos10::Error::LibraryNotFound> at the first call. A wrong number
of arguments dies with a plain message.

=head1 LICENSE

MIT OR Apache-2.0 (c) Kevin J. Rice.

=cut
