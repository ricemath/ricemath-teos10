package main;
use 5.020;
use strict;
use warnings;
use Carp    qw(croak);
use FindBin qw($Bin);
use lib "$Bin/lib";
use Skip qw(library_reason);
require Test2::V0;
Test2::V0->import;
require Math::RiceMath::Teos10::Bulk;
Math::RiceMath::Teos10::Bulk->import(
    qw(function_id input_count output_count stats_size call_stats stats_merge summary_merge));
my $skip_reason = library_reason();
plan( skip_all => $skip_reason ) if defined $skip_reason;

# Given bulk metadata, when queried, then known and unknown functions keep the C contract.
my $id = function_id('sigma1');
cmp_ok( $id, '>=', 0, 'known function' );
is( input_count($id),          2, 'input columns' );
is( output_count($id),         1, 'output columns' );
is( function_id('absent'),    -1, 'unknown name' );
is( input_count(4294967295),  -1, 'unknown input count' );
is( output_count(4294967295), -1, 'unknown output count' );
cmp_ok( stats_size(), '>', 0, 'statistics ABI size' );

# Given empty columns, when called and merged, then no values or failed rows are invented.
my $empty = call_stats( $id, [ [], [] ] );
is( $empty->{outputs},                 [ [] ], 'empty output' );
is( $empty->{status},                  [],     'empty status' );
is( $empty->{stats}->summary->{count}, 0,      'empty summary' );
is( summary_merge( $empty->{stats}->summary, $empty->{stats}->summary )->{count}, 0,
    'empty merge' );
ok( dies( sub { call_stats( $id,        [ [1], [] ] ) } ), 'unequal columns rejected' );
ok( dies( sub { call_stats( 4294967295, [] ) } ),          'unknown id rejected' );

# Given repository reference data, when replayed, then values and split statistics agree.
SKIP: {
    my $path = "$Bin/../../tests/data/ct_props2.tsv";
    skip( 'repository reference data absent', 1 ) if !-f $path;
    open my $fh, '<', $path or croak "open: $!";
    my @rows;
    while ( my $line = <$fh> ) {
        my @f = split /\t/xms, $line;
        push @rows, \@f if $f[0] eq 'sigma1' && $f[5] eq '-';
    }
    close $fh or croak "close: $!";
    my @inputs;
    for my $i ( 2 .. 3 ) {
        push @inputs, [ map { $_->[$i] + 0 } @rows ];
    }
    my $whole = call_stats( $id, \@inputs,
        { limits => [0], histogram => [ -100, 100, 4 ], groups => [ (0) x @rows ] } );
    for my $i ( 0 .. $#rows ) {
        my $bound = $rows[$i][9] * ( 2**-52 ) * $rows[$i][8];
        cmp_ok( abs( $whole->{outputs}[0][$i] - $rows[$i][6] ), '<=', $bound, "reference row $i" );
    }
    is( $whole->{status},           [ (0) x @rows ], 'all reference rows succeed' );
    is( $whole->{stats}->first_row, scalar @rows,    'whole call advances row numbering' );
    my $by_name = call_stats( 'sigma1', \@inputs );
    is( $by_name->{outputs},          $whole->{outputs}, 'name and id produce the same columns' );
    is( $whole->{stats}->groups->[0], $whole->{stats}->summary, 'one group has the whole summary' );

    # Given derivative reference components, when called, then both result columns replay.
    open my $derivatives, '<', "$Bin/../../tests/data/ct_derivs.tsv" or croak "open: $!";
    my @components;
    while ( my $line = <$derivatives> ) {
        my @f = split /\t/xms, $line;
        push @components, \@f if $f[0] eq 'ct_first_derivatives' && $f[5] eq '-';
    }
    close $derivatives or croak "close: $!";
    my @samples = grep { $_->[4] == 0 } @components;
    my @columns;
    for my $i ( 1 .. 2 ) {
        push @columns, [ map { $_->[$i] + 0 } @samples ];
    }
    my $both = call_stats( 'ct_first_derivatives', \@columns );
    is( scalar @{ $both->{outputs} }, 2, 'two derivative columns' );
    for my $i ( 0 .. $#components ) {
        my $f = $components[$i];
        cmp_ok(
            abs( $both->{outputs}[ $f->[4] ][ int( $i / 2 ) ] - $f->[6] ),
            '<=',
            $f->[8] * ( 2**-52 ) * $f->[7],
            "derivative reference $i"
        );
    }
    my $half = int( @rows / 2 );
    my @parts;
    for my $range ( [ 0, $half - 1 ], [ $half, $#rows ] ) {
        my @chunk = map { [ @{$_}[ $range->[0] .. $range->[1] ] ] } @inputs;
        push @parts,
            call_stats(
            $id,
            \@chunk,
            {   first_row => $range->[0],
                limits    => [0],
                histogram => [ -100, 100, 4 ],
                groups    => [ (0) x @rows ],
                values    => 0
            }
            )->{stats};
    }
    my $source_summary = $parts[0]->summary;
    my %saved_summary  = %{$source_summary};
    my $merged         = summary_merge( $source_summary, $parts[1]->summary );
    is( $source_summary, \%saved_summary, 'summary merge preserves source' );
    stats_merge(@parts);
    is( $parts[0]->summary->{count}, scalar @rows, 'merged count' );
    cmp_ok( abs( $parts[0]->summary->{mean} - $whole->{stats}->summary->{mean} ),
        '<', 1e-12, 'merged mean' );
    is( $merged,              $parts[0]->summary,         'summary and statistics merges agree' );
    is( $parts[0]->limits,    $whole->{stats}->limits,    'merged limits' );
    is( $parts[0]->histogram, $whole->{stats}->histogram, 'merged histogram' );
    is( $parts[0]->groups->[0]{count}, scalar @rows,      'merged groups' );
    my $continued = call_stats( $id, \@inputs, { stats => $empty->{stats}, values => 0 } );
    is( $continued->{outputs},          undef,        'statistics only' );
    is( $continued->{stats}->first_row, scalar @rows, 'continued row numbering' );
}

# Given failed rows and incompatible shapes, when called or merged, then errors stay observable.
my $bad = call_stats( $id, [ [-1], [0] ] );
is( $bad->{stats}->summary->{failed}, 1, 'failed row counted' );
cmp_ok( $bad->{status}[0], '!=', 0, 'failed row status' );
my $limited         = call_stats( $id, [ [], [] ], { limits => [0] } );
my $before_mismatch = $empty->{stats}->summary;
ok( dies( sub { stats_merge( $empty->{stats}, $limited->{stats} ) } ),
    'mismatched statistics rejected' );
is( $empty->{stats}->summary, $before_mismatch, 'rejected merge preserves destination' );
ok( dies( sub { call_stats( $id, [ [0], [0] ], { histogram => [ 1, 0, 2 ] } ) } ),
    'invalid histogram rejected' );
ok( dies( sub { call_stats( $id, [ [0], [0] ], { groups => [] } ) } ), 'short group ids rejected' );
done_testing();
1;
