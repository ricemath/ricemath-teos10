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
    if !-f "$Bin/../../tests/data/freezing_air.tsv";

# Given the independent reference rows, when both precisions run, then values and errors agree.
for my $single ( 0, 1 ) {
    my $suffix = $single ? '_f32' : q{};
    my $eps    = 2**( $single ? -23 : -52 );
    open my $fh, q{<}, "$Bin/../../tests/data/freezing_air$suffix.tsv" or croak "open: $!";
    my @lines = <$fh>;
    close $fh or croak "close: $!";
    my $rows = 0;
    for my $line (@lines) {
        next if $line =~ /\A(?:[#]|function)/xms;
        chomp $line;
        my ( $name, $sa, $p, $fraction, $error, $want, $scale, $k ) = split /\t/xms, $line;
        my $call   = Math::RiceMath::Teos10->can("$name$suffix");
        my $got    = eval { $call->( $sa + 0, $p + 0, $fraction + 0 ) };
        my $thrown = $@;
        if ( $error eq q{-} ) {
            ok( !$thrown, "$name$suffix succeeds" );
            cmp_ok( abs( $got - $want ), q{<=}, $k * $eps * $scale, "$name$suffix bound" );
        }
        else {
            my ( undef, $field ) = split /:/xms, $error;
            ok( ref $thrown, "$name$suffix throws" );
            is( $thrown->field, $field, "$name$suffix field" );
        }
        $rows++;
    }
    is( $rows, 110, "all $suffix reference rows" );
}
done_testing();
1;
