package main;
use 5.020;
use strict;
use warnings;
use FindBin qw($Bin);
use lib "$Bin/lib";
require Test2::V0;
Test2::V0->import;
require Replay;

plan( skip_all => q{repository checkout required} )
    if !defined $ENV{RICEMATH_TEOS10_RESULTS} && !-e "$Bin/../../.git";

# Given the fixture results of the Rust core, when each row runs through the public subs,
# then status, result bits and detail field are equal.
my $path = $ENV{RICEMATH_TEOS10_RESULTS}
    // die "RICEMATH_TEOS10_RESULTS is not set: point it at the fixture results file\n";

my $data = Replay::read_results($path);
my @rows = @{ $data->{rows} };
ok( defined $data->{end}, 'END line present' );
is( scalar @rows, $data->{end}, 'R count equals END' );

my ( %seen, @differences );
for my $row (@rows) {
    my ( $precision, $name, $id, $args, $code, $results, $field ) = @{$row};
    $seen{"$precision:$name"} = 1;
    my $got = eval { Replay::replay_row( $precision, $name, $args ) };
    if ( !$got ) {
        push @differences, "$precision $name $id: $@";
        next;
    }
    my ( $status, $bits, $detail ) = @{$got};
    my @want       = $code == 0     ? split( /,/xms, $results ) : ();
    my $want_field = $field eq q{-} ? q{}                       : $field;
    if ( $status != $code ) {
        push @differences, "$precision $name $id: status $status, want $code";
    }
    elsif ( join( q{,}, @{$bits} ) ne join( q{,}, @want ) ) {
        push @differences, "$precision $name $id: bits differ";
    }
    elsif ( $code != 0 && $detail ne $want_field ) {
        push @differences, "$precision $name $id: field '$detail', want '$want_field'";
    }
}
note( scalar(@rows) . ' lines replayed, ' . scalar(@differences) . ' differences' );
note($_) for @differences[ 0 .. ( $#differences < 9 ? $#differences : 9 ) ];
is( \@differences, [], 'every R line has equal status, bits and field' );

my @names = Replay::function_names( \@rows );
is( scalar @names, 37, 'the fixture covers 37 functions' );
for my $precision (qw(f64 f32)) {
    my @missing = grep { !$seen{"$precision:$_"} } @names;
    is( \@missing, [], "every function has a $precision line" );
}

done_testing();
1;
