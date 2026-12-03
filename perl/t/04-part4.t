package main;

use 5.020;
use strict;
use warnings;
use Carp    qw(croak);
use FindBin qw($Bin);
require Test2::V0;
Test2::V0->import;
require Math::RiceMath::Teos10;

# Given two valid inputs (including zero salinity), when each precision runs,
# then every output has the Rust core bits. Cases below come from one Rust run.
my @cases = (
    [ 'rho',                                     [ 35,   10, 1000 ], ['40901d1fe76c3aba'] ],
    [ 'rho',                                     [ 1,    5,  0 ],    ['408f4627315d9152'] ],
    [ 'rho_f32',                                 [ 35,   10, 1000 ], ['4480e900'] ],
    [ 'rho_f32',                                 [ 1,    5,  0 ],    ['447a3137'] ],
    [ 'specvol',                                 [ 35,   10, 1000 ], ['3f4fc629794fdf32'] ],
    [ 'specvol',                                 [ 1,    5,  0 ],    ['3f505f149aa0306d'] ],
    [ 'specvol_f32',                             [ 35,   10, 1000 ], ['3a7e314b'] ],
    [ 'specvol_f32',                             [ 1,    5,  0 ],    ['3a82f8a6'] ],
    [ 'alpha',                                   [ 35,   10, 1000 ], ['3f286b850b3873da'] ],
    [ 'alpha',                                   [ 1,    5,  0 ],    ['3eee4718d183524a'] ],
    [ 'alpha_f32',                               [ 35,   10, 1000 ], ['39435c26'] ],
    [ 'alpha_f32',                               [ 1,    5,  0 ],    ['377238bb'] ],
    [ 'beta',                                    [ 35,   10, 1000 ], ['3f4858fc89362730'] ],
    [ 'beta',                                    [ 1,    5,  0 ],    ['3f4a0ffeac9fc256'] ],
    [ 'beta_f32',                                [ 35,   10, 1000 ], ['3a42c7e1'] ],
    [ 'beta_f32',                                [ 1,    5,  0 ],    ['3a507ff2'] ],
    [ 'sound_speed',                             [ 35,   10, 1000 ], ['409789994bd47912'] ],
    [ 'sound_speed',                             [ 1,    5,  0 ],    ['409649335a53a3bf'] ],
    [ 'sound_speed_f32',                         [ 35,   10, 1000 ], ['44bc4cc9'] ],
    [ 'sound_speed_f32',                         [ 1,    5,  0 ],    ['44b2499b'] ],
    [ 'sigma0',                                  [ 35,   10 ], ['403ad31baaf1ae40'] ],
    [ 'sigma0',                                  [ 1,    5 ],  ['3fe89cc576454800'] ],
    [ 'sigma0_f32',                              [ 35,   10 ], ['41d698c0'] ],
    [ 'sigma0_f32',                              [ 1,    5 ],  ['3f44dc00'] ],
    [ 'sigma1',                                  [ 35,   10 ], ['403f47f9db0eae80'] ],
    [ 'sigma1',                                  [ 1,    5 ],  ['401684d20faec200'] ],
    [ 'sigma1_f32',                              [ 35,   10 ], ['41fa4000'] ],
    [ 'sigma1_f32',                              [ 1,    5 ],  ['40b42700'] ],
    [ 'sigma2',                                  [ 35,   10 ], ['4041d1c7bd385160'] ],
    [ 'sigma2',                                  [ 1,    5 ],  ['4024c331dacf6a80'] ],
    [ 'sigma2_f32',                              [ 35,   10 ], ['420e8e40'] ],
    [ 'sigma2_f32',                              [ 1,    5 ],  ['41261900'] ],
    [ 'sigma3',                                  [ 35,   10 ], ['4043f33819674b00'] ],
    [ 'sigma3',                                  [ 1,    5 ],  ['402e0d01bf4869c0'] ],
    [ 'sigma3_f32',                              [ 35,   10 ], ['421f99c0'] ],
    [ 'sigma3_f32',                              [ 1,    5 ],  ['41706880'] ],
    [ 'sigma4',                                  [ 35,   10 ], ['40460899991c1ee0'] ],
    [ 'sigma4',                                  [ 1,    5 ],  ['40339061953fe020'] ],
    [ 'sigma4_f32',                              [ 35,   10 ], ['423044e0'] ],
    [ 'sigma4_f32',                              [ 1,    5 ],  ['419c8340'] ],
    [ 'enthalpy',                                [ 35,   10, 1000 ], ['40e83c8944401cf7'] ],
    [ 'enthalpy',                                [ 1,    5,  0 ],    ['40d37dd5bf0c17ed'] ],
    [ 'enthalpy_f32',                            [ 35,   10, 1000 ], ['4741e44a'] ],
    [ 'enthalpy_f32',                            [ 1,    5,  0 ],    ['469beeae'] ],
    [ 'internal_energy',                         [ 35,   10, 1000 ], ['40e3742b8f7a7460'] ],
    [ 'internal_energy',                         [ 1,    5,  0 ],    ['40d36485ee1e02f0'] ],
    [ 'internal_energy_f32',                     [ 35,   10, 1000 ], ['471ba15c'] ],
    [ 'internal_energy_f32',                     [ 1,    5,  0 ],    ['469b242f'] ],
    [ 'kappa',                                   [ 35,   10, 1000 ], ['3dfd5d4e944efd6d'] ],
    [ 'kappa',                                   [ 1,    5,  0 ],    ['3e00e0801d707df4'] ],
    [ 'kappa_f32',                               [ 35,   10, 1000 ], ['2feaea77'] ],
    [ 'kappa_f32',                               [ 1,    5,  0 ],    ['30070402'] ],
    [ 'alpha_on_beta',                           [ 35,   10, 1000 ], ['3fd00c2dd913e1b3'] ],
    [ 'alpha_on_beta',                           [ 1,    5,  0 ],    ['3f9296788bd5c807'] ],
    [ 'alpha_on_beta_f32',                       [ 35,   10, 1000 ], ['3e80616f'] ],
    [ 'alpha_on_beta_f32',                       [ 1,    5,  0 ],    ['3c94b3c0'] ],
    [ 'specvol_anom_standard',                   [ 35,   10, 1000 ], ['3eb82fd4da17c000'] ],
    [ 'specvol_anom_standard',                   [ 1,    5,  0 ],    ['3efbdc63cdb9fe80'] ],
    [ 'specvol_anom_standard_f32',               [ 35,   10, 1000 ], ['35c18000'] ],
    [ 'specvol_anom_standard_f32',               [ 1,    5,  0 ],    ['37dee360'] ],
    [ 'dynamic_enthalpy',                        [ 35,   10, 1000 ], ['40c2face14d01428'] ],
    [ 'dynamic_enthalpy',                        [ 1,    5,  0 ],    ['0000000000000000'] ],
    [ 'dynamic_enthalpy_f32',                    [ 35,   10, 1000 ], ['4617d670'] ],
    [ 'dynamic_enthalpy_f32',                    [ 1,    5,  0 ],    ['00000000'] ],
    [ 'sa_from_rho',                             [ 1030, 10, 1000 ], ['4040a9f669851014'] ],
    [ 'sa_from_rho',                             [ 1001, 5,  0 ],    ['3ff4a4b92fabc42f'] ],
    [ 'sa_from_rho_f32',                         [ 1030, 10, 1000 ], ['42054fb3'] ],
    [ 'sa_from_rho_f32',                         [ 1001, 5,  0 ],    ['3fa525c9'] ],
    [ 'ct_maxdensity',                           [ 1,    1000 ], ['3ffcc9771bcb43e8'] ],
    [ 'ct_maxdensity',                           [ 0,    0 ],    ['4010dbf38891d9da'] ],
    [ 'ct_maxdensity_f32',                       [ 1,    1000 ], ['3fe64bb9'] ],
    [ 'ct_maxdensity_f32',                       [ 0,    0 ],    ['4086df9c'] ],
    [ 't_freezing',                              [ 35,   1000 ], ['c00564185347e12d'] ],
    [ 't_freezing',                              [ 1,    0 ],    ['bfab815956f7af5d'] ],
    [ 't_freezing_f32',                          [ 35,   1000 ], ['c02b20bf'] ],
    [ 't_freezing_f32',                          [ 1,    0 ],    ['bd5c0aca'] ],
    [ 'ct_freezing',                             [ 35,   1000 ], ['c005872afe0309da'] ],
    [ 'ct_freezing',                             [ 1,    0 ],    ['bfa3ffb6b11e5317'] ],
    [ 'ct_freezing_f32',                         [ 35,   1000 ], ['c02c3957'] ],
    [ 'ct_freezing_f32',                         [ 1,    0 ],    ['bd1ffdb5'] ],
    [ 't_freezing_dsa',                          [ 35,   1000 ], ['bfad4070480f9d9f'] ],
    [ 't_freezing_dsa',                          [ 1,    0 ],    ['bfac3a6f74001257'] ],
    [ 't_freezing_dsa_f32',                      [ 35,   1000 ], ['bd6a0380'] ],
    [ 't_freezing_dsa_f32',                      [ 1,    0 ],    ['bd61d37b'] ],
    [ 't_freezing_dp',                           [ 35,   1000 ], ['be74f0290e4154f9'] ],
    [ 't_freezing_dp',                           [ 1,    0 ],    ['be73f1a25bae4f17'] ],
    [ 't_freezing_dp_f32',                       [ 35,   1000 ], ['b3a7815b'] ],
    [ 't_freezing_dp_f32',                       [ 1,    0 ],    ['b39f8d0e'] ],
    [ 'latentheat_melting',                      [ 35,   1000 ], ['411405c088ed0adc'] ],
    [ 'latentheat_melting',                      [ 1,    0 ],    ['411457e925a44eb9'] ],
    [ 'latentheat_melting_f32',                  [ 35,   1000 ], ['48a02e04'] ],
    [ 'latentheat_melting_f32',                  [ 1,    0 ],    ['48a2bf4a'] ],
    [ 'sa_freezing_from_t',                      [ -3,   1000 ], ['404453c10c685daf'] ],
    [ 'sa_freezing_from_t',                      [ -1,   0 ],    ['40329e43a3c013c1'] ],
    [ 'sa_freezing_from_t_f32',                  [ -3,   1000 ], ['42229e0a'] ],
    [ 'sa_freezing_from_t_f32',                  [ -1,   0 ],    ['4194f21d'] ],
    [ 'melting_ice_sa_ct_ratio',                 [ 35, 10, 1000, -10 ], ['3fd6bd297deac503'] ],
    [ 'melting_ice_sa_ct_ratio',                 [ 1, 5, 0, -10 ],      ['3f85dd2ebe4f967a'] ],
    [ 'melting_ice_sa_ct_ratio_f32',             [ 35, 10, 1000, -10 ], ['3eb5e94c'] ],
    [ 'melting_ice_sa_ct_ratio_f32',             [ 1, 5, 0, -10 ],      ['3c2ee975'] ],
    [ 'melting_ice_equilibrium_sa_ct_ratio',     [ 35, 1000 ],          ['3fdb491fa1c878f9'] ],
    [ 'melting_ice_equilibrium_sa_ct_ratio',     [ 1, 0 ],              ['3f8886f9ca893999'] ],
    [ 'melting_ice_equilibrium_sa_ct_ratio_f32', [ 35, 1000 ],          ['3eda48fd'] ],
    [ 'melting_ice_equilibrium_sa_ct_ratio_f32', [ 1, 0 ],              ['3c4437ce'] ],
    [   'melting_ice_into_seawater',
        [ 35, 10, 1000, 0.01, -10 ],
        [ '4041533333333333', '4022079fcdb52023' ]
    ],
    [   'melting_ice_into_seawater', [ 1, 5, 0, 0, -10 ], [ '3ff0000000000000', '4014000000000000' ]
    ],
    [ 'melting_ice_into_seawater_f32', [ 35, 10, 1000, 0.01, -10 ], [ '420a999a', '41103d00' ] ],
    [ 'melting_ice_into_seawater_f32', [ 1, 5, 0, 0, -10 ],         [ '3f800000', '40a00000' ] ],
    [ 'ct_freezing_first_derivatives', [ 35, 1000 ], [ 'bfae1a75d09b9a72', 'be758d6c433d02ef' ] ],
    [ 'ct_freezing_first_derivatives', [ 1, 0 ],     [ 'bfac6e2af4d3329d', 'be73dce3b96e11b5' ] ],
    [ 'ct_freezing_first_derivatives_f32', [ 35, 1000 ], [ 'bd70d3ad', 'b3ac6b75' ] ],
    [ 'ct_freezing_first_derivatives_f32', [ 1, 0 ],     [ 'bd637158', 'b39ee71a' ] ],
    [ 'sa_freezing_from_ct',               [ -3, 1000 ], ['4044196dbc03d160'] ],
    [ 'sa_freezing_from_ct',               [ -1, 0 ],    ['4032eaa271dd50bb'] ],
    [ 'sa_freezing_from_ct_f32',           [ -3, 1000 ], ['4220cb6b'] ],
    [ 'sa_freezing_from_ct_f32',           [ -1, 0 ],    ['41975515'] ],
    [ 'pressure_freezing_ct',              [ 35, -3 ],   ['409595fbe9157090'] ],
    [ 'pressure_freezing_ct',              [ 1,  -1 ],   ['409399929164cd0e'] ],
    [ 'pressure_freezing_ct_f32',          [ 35, -3 ],   ['44acafe0'] ],
    [ 'pressure_freezing_ct_f32',          [ 1,  -1 ],   ['449ccc89'] ],
    [ 'pot_enthalpy_ice_freezing',         [ 35, 1000 ], ['c114b73263dcf678'] ],
    [ 'pot_enthalpy_ice_freezing',         [ 1,  0 ],    ['c1145a832067946d'] ],
    [ 'pot_enthalpy_ice_freezing_f32',     [ 35, 1000 ], ['c8a5b992'] ],
    [ 'pot_enthalpy_ice_freezing_f32',     [ 1,  0 ],    ['c8a2d419'] ],
    [ 'n_squared',     [ 35, 15, 0, 34.97, 14.8, 10, 9.81 ], ['3ef4ff7a95cf7ed5'] ],
    [ 'n_squared',     [ 34, 10, 0, 34.1, 8, 500, 9.81 ],    ['3ee05165f32c2061'] ],
    [ 'n_squared_f32', [ 35, 15, 0, 34.97, 14.8, 10, 9.81 ], ['37a7fda9'] ],
    [ 'n_squared_f32', [ 34, 10, 0, 34.1, 8, 500, 9.81 ],    ['37028b15'] ],
    [   'n_squared_profile',
        [ [ 35, 34.97, 34.9 ], [ 15, 14.8, 14 ], [ 0, 10, 100 ], 9.81, [ 0, 0 ], [ 0, 0 ] ],
        [ [ '3ef4ff7a95cf7ed5', '3eea82223b596557' ], [ '4014000000000000', '404b800000000000' ] ]
    ],
    [   'n_squared_profile',
        [ [ 34, 34.1 ], [ 10, 8 ], [ 0, 500 ], 9.81, [0], [0] ],
        [ ['3ee05165f32c2061'], ['406f400000000000'] ]
    ],
    [   'n_squared_profile_f32',
        [ [ 35, 34.97, 34.9 ], [ 15, 14.8, 14 ], [ 0, 10, 100 ], 9.81, [ 0, 0 ], [ 0, 0 ] ],
        [ [ '37a7fda9', '3754112d' ], [ '40a00000', '425c0000' ] ]
    ],
    [   'n_squared_profile_f32',
        [ [ 34, 34.1 ], [ 10, 8 ], [ 0, 500 ], 9.81, [0], [0] ],
        [ ['37028b15'], ['437a0000'] ]
    ],
    [ 'turner_angle',        [ 35, 15, 0, 34.97, 14.8, 10 ],  ['405228354e71ed04'] ],
    [ 'turner_angle',        [ 34, 10, 0, 34.1,  8,    500 ], ['403fab304a4c7102'] ],
    [ 'turner_angle_f32',    [ 35, 15, 0, 34.97, 14.8, 10 ],  ['4291412f'] ],
    [ 'turner_angle_f32',    [ 34, 10, 0, 34.1,  8,    500 ], ['41fd59ea'] ],
    [ 'stability_ratio',     [ 35, 15, 0, 34.97, 14.8, 10 ],  ['3ffe91862f29d6d5'] ],
    [ 'stability_ratio',     [ 34, 10, 0, 34.1,  8,    500 ], ['c010e147f07ebd60'] ],
    [ 'stability_ratio_f32', [ 35, 15, 0, 34.97, 14.8, 10 ],  ['3ff48eb0'] ],
    [ 'stability_ratio_f32', [ 34, 10, 0, 34.1,  8,    500 ], ['c0870ac7'] ],
    [   'turner_profile',
        [ [ 35, 34.97, 34.9 ], [ 15, 14.8, 14 ], [ 0, 10, 100 ], [ 0, 0 ], [ 0, 0 ], [ 0, 0 ] ],
        [   [ '405228354e71ed04', '404f23e34fffc415' ],
            [ '3ffe91862f29d6d5', '4009b74ff7da981b' ],
            [ '4014000000000000', '404b800000000000' ]
        ]
    ],
    [   'turner_profile',
        [ [ 34, 34.1 ], [ 10, 8 ], [ 0, 500 ], [0], [0], [0] ],
        [ ['403fab304a4c7102'], ['c010e147f07ebd60'], ['406f400000000000'] ]
    ],
    [   'turner_profile_f32',
        [ [ 35, 34.97, 34.9 ], [ 15, 14.8, 14 ], [ 0, 10, 100 ], [ 0, 0 ], [ 0, 0 ], [ 0, 0 ] ],
        [ [ '4291412f', '42791f07' ], [ '3ff48eb0', '404dbabd' ], [ '40a00000', '425c0000' ] ]
    ],
    [   'turner_profile_f32',
        [ [ 34, 34.1 ], [ 10, 8 ],    [ 0, 500 ], [0], [0], [0] ],
        [ ['41fd59ea'], ['c0870ac7'], ['437a0000'] ]
    ],
    [ 'grav',     [ 45, -1000 ], ['40239de8b653038f'] ],
    [ 'grav',     [ 0,   0 ],    ['40238f8705425f20'] ],
    [ 'grav_f32', [ 45, -1000 ], ['411cef45'] ],
    [ 'grav_f32', [ 0,   0 ],    ['411c7c38'] ],
);
is( scalar @cases, 148, "37 functions, two precisions, two inputs" );
for my $case (@cases) {
    my ( $name, $args, $bits ) = @{$case};
    my $sub = Math::RiceMath::Teos10->can($name);
    ok( $sub, "$name exists" ) or next;
    my $value = $sub->( @{$args} );
    if ( $name =~ /_profile(?:_f32)?\z/xms ) {
        my $first  = $name =~ /n_squared/xms ? 4    : 3;
        my $format = $name =~ /_f32\z/xms    ? 'f>' : 'd>';
        is( [   map {
                    [ map { unpack 'H*', pack $format, $_ } @{$_} ]
                } @{$args}[ $first .. 5 ]
            ],
            $bits,
            "$name Rust bits"
        );
        next;
    }
    my @out    = ref $value           ? @{$value} : ($value);
    my $format = $name =~ /_f32\z/xms ? 'f>'      : 'd>';
    is( [ map { unpack 'H*', pack $format, $_ } @out ], $bits, "$name Rust bits" );
    my $error = dies( sub { $sub->() } );
    like( $error, qr/needs\s\d+\sarguments/xms, "$name checks arity" );
}

# Given an invalid argument in each module, when called, then the exception
# preserves every field of the C detail, including its encoded argument position.
for my $case (
    [ 'rho',        [ -1, 10, 0 ],                    257, 'sa' ],
    [ 't_freezing', [ -1, 0 ],                        257, 'sa' ],
    [ 'n_squared',  [ -1, 10, 0, 35, 5, 1000, 9.81 ], 257, 'sa1' ],
    )
{
    my ( $name, $args, $status, $field ) = @{$case};
    for my $suffix ( q{}, '_f32' ) {
        my $sub = Math::RiceMath::Teos10->can("$name$suffix");
        ok( $sub, "$name$suffix error function exists" ) or next;
        my $error = dies( sub { $sub->( @{$args} ) } );
        isa_ok( $error, ['Math::RiceMath::Teos10::Error::InvalidInput'] );
        is( $error->status,    $status,                  'encoded status' );
        is( $error->kind,      1,                        'kind' );
        is( $error->kind_name, 'invalid_input',          'kind name' );
        is( $error->position,  int( $status / 256 ) - 1, 'position' );
        is( $error->field,     $field,                   'field' );
        is( $error->reason,
            (   $field eq 'sa1'
                ? 'must be finite and greater than 0'
                : 'must be finite and at least 0'
            ),
            'reason'
        );

        for my $key (qw(set expected found index expected_value found_value)) {
            is( $error->$key, 0, "$key cleared" );
        }
    }
}

# Given the export table, when its POD is read, then every exported name is covered.
my $source = do {
    local $/ = undef;
    open my $fh, '<', "$Bin/../lib/Math/RiceMath/Teos10.pm" or croak "Cannot open module: $!";
    my $text = <$fh>;
    close $fh or croak "Cannot close module: $!";
    $text;
};
my ( undef, $pod ) = split /__END__/xms, $source, 2;
for my $name (@Math::RiceMath::Teos10::EXPORT_OK) {
    my $base = $name =~ s/_f32\z//xmsr;
    like( $pod, qr/\bC<\Q$base\E\(/xms, "POD of $name" );
}

done_testing();

1;
