package main;
use 5.020;
use strict;
use warnings;
use Carp    qw(croak);
use FindBin qw($Bin);
require Test2::V0;
Test2::V0->import;
require Math::RiceMath::Teos10;

plan( skip_all => q{repository reference data required} )
    if !-f "$Bin/../../tests/data/geo_frazil.tsv";

# Given the reference rows, when the f64 functions run, then the three values agree.
open my $fh, q{<}, "$Bin/../../tests/data/geo_frazil.tsv" or croak "open: $!";
my @lines = <$fh>;
close $fh or croak "close: $!";
my $rows = 0;
for my $line (@lines) {
    next if $line !~ /\Afrazil_/xms;
    chomp $line;
    my ( $name, @f ) = split /\t/xms, $line;
    my $call = Math::RiceMath::Teos10->can($name);
    my $got  = $call->( map { $_ + 0 } @f[ 0 .. 2 ] );
    for my $i ( 0 .. 2 ) {
        my $want = $f[ 3 + $i ];
        cmp_ok(
            abs( $got->[$i] - $want ),
            q{<=},
            1e-9 * ( abs $want > 1 ? abs $want : 1 ),
            "$name value $i"
        );
    }
    $rows++;
}
ok( $rows >= 3, 'frazil rows' );

# Given a NaN input, when each function runs, then it throws InvalidInput.
for my $name (qw(frazil_ratios_adiabatic frazil_properties frazil_properties_potential)) {
    my $call   = Math::RiceMath::Teos10->can($name);
    my $thrown = eval { $call->( 'nan' + 0, 10, 0.01 ); 0 } // $@;
    ok( ref $thrown, "$name throws" );
}
done_testing();
1;
