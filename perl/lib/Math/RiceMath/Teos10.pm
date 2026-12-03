package Math::RiceMath::Teos10;

use 5.020;
use strict;
use warnings;
use Carp qw(croak);
use Exporter qw(import);
use Math::RiceMath::Teos10::Error ();
use Math::RiceMath::Teos10::FFI   ();

our $VERSION   = '0.1.0';
our @EXPORT_OK = ();

# One line for each function: Rust name, then the argument names of the Rust function.
# The C name is rm_teos10_<name>; the f32 twin adds the suffix _f32.
my @TABLE = (
    [ 'gibbs',                    qw(ns nt np sa t p) ],
    [ 'chem_potential_water_t',   qw(sa t p) ],
    [ 'chem_potential_relative_t', qw(sa t p) ],
    [ 'dilution_coefficient_t',   qw(sa t p) ],
    [ 'rho_t',                    qw(sa t p) ],
    [ 'specvol_t',                qw(sa t p) ],
    [ 'alpha_wrt_t',              qw(sa t p) ],
    [ 'beta_const_t',             qw(sa t p) ],
    [ 'kappa_t',                  qw(sa t p) ],
    [ 'kappa_const_t',            qw(sa t p) ],
    [ 'sound_speed_t',            qw(sa t p) ],
    [ 'entropy_t',                qw(sa t p) ],
    [ 'enthalpy_t',               qw(sa t p) ],
    [ 'internal_energy_t',        qw(sa t p) ],
    [ 'cp_t',                     qw(sa t p) ],
    [ 'gibbs_ice',                qw(nt np t p) ],
    (   map { [ $_, qw(t p) ] }
            qw(rho_ice entropy_ice enthalpy_ice internal_energy_ice cp_ice specvol_ice
            alpha_wrt_t_ice kappa_t_ice pt0_from_t_ice kappa_ice sound_speed_ice
            adiabatic_lapse_rate_ice pressure_coefficient_ice helmholtz_energy_ice
            chem_potential_water_ice)
    ),
    [ 'pt_from_t_ice',  qw(t p p_ref) ],
    [ 't_from_pt0_ice', qw(pt0 p) ],
);

my %ORDER = map { $_ => 1 } qw(ns nt np);

sub _make_sub {
    my ( $name, $suffix, $args ) = @_;
    my $float = $suffix ? 'float' : 'double';
    my @types = map { $ORDER{$_} ? 'uint32' : $float } @{$args};
    my $count = scalar @types;
    my $call;
    return sub {
        croak "$name$suffix needs $count arguments (@{$args})" if @_ != $count;
        $call //= Math::RiceMath::Teos10::FFI::bind_function( "rm_teos10_$name$suffix", \@types, $float );
        my $detail = Math::RiceMath::Teos10::FFI::new_detail();
        my $out;
        Math::RiceMath::Teos10::FFI::check( $call->( @_, \$out, $detail ), $detail );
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

    use Math::RiceMath::Teos10 qw(rho_t rho_t_f32);
    my $rho = rho_t( 35.16504, 10, 1000 );

=head1 DESCRIPTION

This distribution binds the RiceMath TEOS-10 C library with FFI::Platypus 2.x.
Each function has an f64 form and an f32 twin with the suffix C<_f32>. The f32 twin
computes in single precision. Arguments follow the Rust functions. C<sa> is in g/kg,
C<t> and C<pt0> in degrees C, C<p> and C<p_ref> are sea pressure in dbar. The orders
C<ns>, C<nt> and C<np> are non-negative integers. Every function returns one number.
The module does not export a name by default. The library path is described in
L<Math::RiceMath::Teos10::FFI>.

=head1 FUNCTIONS

=head2 gibbs

=over 4

=item C<gibbs( ns, nt, np, sa, t, p )>, C<gibbs_f32( ns, nt, np, sa, t, p )>

=back

=head2 chemical

=over 4

=item C<chem_potential_water_t( sa, t, p )>, C<chem_potential_water_t_f32( sa, t, p )>

=item C<chem_potential_relative_t( sa, t, p )>, C<chem_potential_relative_t_f32( sa, t, p )>

=item C<dilution_coefficient_t( sa, t, p )>, C<dilution_coefficient_t_f32( sa, t, p )>

=back

=head2 density

=over 4

=item C<rho_t( sa, t, p )>, C<rho_t_f32( sa, t, p )>

=item C<specvol_t( sa, t, p )>, C<specvol_t_f32( sa, t, p )>

=item C<alpha_wrt_t( sa, t, p )>, C<alpha_wrt_t_f32( sa, t, p )>

=item C<beta_const_t( sa, t, p )>, C<beta_const_t_f32( sa, t, p )>

=item C<kappa_t( sa, t, p )>, C<kappa_t_f32( sa, t, p )>

=item C<kappa_const_t( sa, t, p )>, C<kappa_const_t_f32( sa, t, p )>

=item C<sound_speed_t( sa, t, p )>, C<sound_speed_t_f32( sa, t, p )>

=back

=head2 energy

=over 4

=item C<entropy_t( sa, t, p )>, C<entropy_t_f32( sa, t, p )>

=item C<enthalpy_t( sa, t, p )>, C<enthalpy_t_f32( sa, t, p )>

=item C<internal_energy_t( sa, t, p )>, C<internal_energy_t_f32( sa, t, p )>

=item C<cp_t( sa, t, p )>, C<cp_t_f32( sa, t, p )>

=back

=head2 ice

=over 4

=item C<gibbs_ice( nt, np, t, p )>, C<gibbs_ice_f32( nt, np, t, p )>

=item C<rho_ice( t, p )>, C<rho_ice_f32( t, p )>

=item C<entropy_ice( t, p )>, C<entropy_ice_f32( t, p )>

=item C<enthalpy_ice( t, p )>, C<enthalpy_ice_f32( t, p )>

=item C<internal_energy_ice( t, p )>, C<internal_energy_ice_f32( t, p )>

=item C<cp_ice( t, p )>, C<cp_ice_f32( t, p )>

=item C<specvol_ice( t, p )>, C<specvol_ice_f32( t, p )>

=item C<alpha_wrt_t_ice( t, p )>, C<alpha_wrt_t_ice_f32( t, p )>

=item C<kappa_t_ice( t, p )>, C<kappa_t_ice_f32( t, p )>

=item C<pt0_from_t_ice( t, p )>, C<pt0_from_t_ice_f32( t, p )>

=item C<kappa_ice( t, p )>, C<kappa_ice_f32( t, p )>

=item C<sound_speed_ice( t, p )>, C<sound_speed_ice_f32( t, p )>

=item C<adiabatic_lapse_rate_ice( t, p )>, C<adiabatic_lapse_rate_ice_f32( t, p )>

=item C<pressure_coefficient_ice( t, p )>, C<pressure_coefficient_ice_f32( t, p )>

=item C<helmholtz_energy_ice( t, p )>, C<helmholtz_energy_ice_f32( t, p )>

=item C<chem_potential_water_ice( t, p )>, C<chem_potential_water_ice_f32( t, p )>

=item C<pt_from_t_ice( t, p, p_ref )>, C<pt_from_t_ice_f32( t, p, p_ref )>

=item C<t_from_pt0_ice( pt0, p )>, C<t_from_pt0_ice_f32( pt0, p )>

=back

=head1 ERRORS

A function throws an object of a subclass of L<Math::RiceMath::Teos10::Error> when
the C library returns a non-zero status: C<InvalidInput>, C<NoValue>, C<NoConvergence>,
C<NullPointer>, C<Panic> or C<UnknownError>. The object holds the status, the kind,
the field, the reason and the number fields of the C detail. When the library file is
missing, the first call throws C<Math::RiceMath::Teos10::Error::LibraryNotFound>.
A call with a wrong number of arguments dies with a plain message.

=head1 LICENSE

MIT OR Apache-2.0

Copyright Kevin J. Rice.

=cut
