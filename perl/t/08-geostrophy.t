package main;
use 5.020;
use strict;
use warnings;
use Carp    qw(croak);
use FindBin qw($Bin);
require Test2::V0;
Test2::V0->import;
require Math::RiceMath::Teos10;

use lib "$Bin/lib";
use Skip qw(library_reason);
my $skip_reason = library_reason();
plan( skip_all => $skip_reason ) if defined $skip_reason;
plan( skip_all => q{repository reference data required} )
    if !-f "$Bin/../../tests/data/geo_frazil.tsv";

open my $fh, q{<}, "$Bin/../../tests/data/geo_frazil.tsv" or croak "open: $!";
my @lines = <$fh>;
close $fh or croak "close: $!";

my ( @coriolis, @profile );
for my $line (@lines) {
    chomp $line;
    my ( $name, @f ) = split /\t/xms, $line;
    next if !defined $name;
    push @coriolis, [@f] if $name eq 'coriolis';
    push @profile,  [@f] if $name eq 'geo_strf_dyn_height_trapz';
}

sub _column {
    my ($c) = @_;
    return [ map { $_->[$c] + 0 } @profile ];
}
my $tolerance = { q{} => 1e-9, '_f32' => 1e-5 };

# Given the reference latitudes, when coriolis runs, then it has the reference value.
for my $suffix ( q{}, '_f32' ) {
    my $call = Math::RiceMath::Teos10->can("coriolis$suffix");
    for my $row (@coriolis) {
        my $got = $call->( $row->[0] + 0 );
        cmp_ok(
            abs( $got - $row->[1] ),
            q{<=},
            $tolerance->{$suffix} * abs $row->[1],
            "coriolis$suffix at $row->[0]"
        );
    }
}

# Given the reference profile, when each streamfunction runs, then each level has the value.
my @columns = ( [qw(dyn_height 3)], [qw(montgomery 4)] );
for my $suffix ( q{}, '_f32' ) {
    for my $column (@columns) {
        my ( $kind, $index ) = @{$column};
        my $call   = Math::RiceMath::Teos10->can("geo_strf_${kind}_trapz$suffix");
        my @series = map { _column($_) } 0 .. 2;
        my $got    = $call->( @series, 1000 );
        is( scalar @{$got}, scalar @profile, "geo_strf_${kind}_trapz$suffix length" );
        for my $i ( 0 .. $#profile ) {
            my $want = $profile[$i][$index];
            cmp_ok(
                abs( $got->[$i] - $want ),
                q{<=},
                $tolerance->{$suffix} * ( 1 + abs $want ) + 1e-3 * ( $suffix ? 1 : 0 ),
                "geo_strf_${kind}_trapz$suffix level $i"
            );
        }
    }
}

# Given equal streamfunctions, when geostrophic_velocity runs, then the velocity is zero.
for my $suffix ( q{}, '_f32' ) {
    is( Math::RiceMath::Teos10->can("geostrophic_velocity$suffix")->( 1, 1, 1000, 30 ),
        0, "geostrophic_velocity$suffix zero" );
}

# Given an invalid input, when each function runs, then it throws InvalidInput.
for my $suffix ( q{}, '_f32' ) {
    my $coriolis = Math::RiceMath::Teos10->can("coriolis$suffix");
    ok( dies( sub { $coriolis->(100) } ), "coriolis$suffix latitude 100" );
    my $velocity = Math::RiceMath::Teos10->can("geostrophic_velocity$suffix");
    ok( dies( sub { $velocity->( 1, 2, 1000, 'nan' + 0 ) } ), "geostrophic_velocity$suffix NaN" );
    for my $kind (qw(dyn_height montgomery)) {
        my $call = Math::RiceMath::Teos10->can("geo_strf_${kind}_trapz$suffix");
        ok( dies( sub { $call->( [35], [ 10, 9 ], [0], 1000 ) } ),
            "geo_strf_${kind}_trapz$suffix lengths" );
    }
}
done_testing();
1;
