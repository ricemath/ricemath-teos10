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
    if !-f "$Bin/../../tests/data/uncertain_reference.tsv";

open my $fh, q{<}, "$Bin/../../tests/data/uncertain_reference.tsv" or croak "open: $!";
my @lines = <$fh>;
close $fh or croak "close: $!";

# Given the reference rows, when records (mixed with plain numbers) are passed, then value has the
# bits of the plain call, and the gradient agrees with the file.
my $rows = 0;
for my $line (@lines) {
    next if $line =~ /\A(?:[#]|function)/xms;
    chomp $line;
    my ( $name, @x ) = split /\t/xms, $line;
    my $sea = $name =~ s/\Asw://xms;
    next if $name =~ /\Agibbs_ice_/xms || $name eq 'pt_from_t_ice';
    my $call  = Math::RiceMath::Teos10->can($name) or next;
    my $n     = $sea ? 3 : 2;
    my @in    = map { $_ + 0 } @x[ 0 .. $n - 1 ];
    my @d     = map { $_ + 0 } @x[ 4 .. 3 + $n ];
    my $plain = $call->(@in);
    ok( !ref $plain, "$name plain call gives a number" );
    my $got = $call->( map { { value => $_, std_dev => 0.01 } } @in );
    is( $got->{value}, $plain, "$name value has the bits of the plain result" );
    my $scale = 0;
    for my $v (@d) { $scale = abs $v if abs $v > $scale }

    for my $i ( 0 .. $n - 1 ) {
        cmp_ok( abs( $got->{gradient}[$i] - $d[$i] ), q{<=}, 1e-9 * $scale, "$name gradient $i" );
    }
    my $mixed = $call->( { value => $in[0], std_dev => 0 }, @in[ 1 .. $n - 1 ] );
    is( $mixed->{std_dev}, 0, "$name exact inputs give std_dev 0" );
    $rows++;
}
cmp_ok( $rows, q{>}, 0, 'rows were compared' );

# Given bad input, when the uncertain call runs, then it throws and names the reason.
{
    my $e
        = dies( sub { Math::RiceMath::Teos10::rho_t( { value => 35, std_dev => -1 }, 10, 1000 ) } );
    is( $e->field, 'std_dev', 'negative std_dev names std_dev' );
    for my $bad ( 9**9**9, -sin 9**9**9 ) {
        $e = dies(
            sub { Math::RiceMath::Teos10::rho_t( { value => 35, std_dev => $bad }, 10, 1000 ) } );
        is( $e->field, 'std_dev', 'infinite or NaN std_dev names std_dev' );
    }
    $e = dies( sub { Math::RiceMath::Teos10::rho_t( { value => -1, std_dev => 0.1 }, 10, 1000 ) } );
    is( $e->field, 'sa', 'nominal value outside the range is an error' );
    my $obj = bless { value => 35 }, 'Math::RiceMath::Uncertain';
    $e = dies( sub { Math::RiceMath::Teos10::rho_t( $obj, 10, 1000 ) } );
    like( "$e", qr/Uncertain\sobject/xms, 'Uncertain object gives a clear error' );
}

# Given an input whose range limit is within 2 std_dev, when called, then carp warns and the result is full.
{
    my @warn;
    local $SIG{__WARN__} = sub { push @warn, @_ };
    my $r = Math::RiceMath::Teos10::rho_t( { value => 0.01, std_dev => 0.01 }, 10, 1000 );
    ok( defined $r->{std_dev}, 'full result' );
    like( "@warn", qr/near_limit:\ sa/xms, 'warning names the input' );
    is( $r->{unavailable}, {}, 'nothing unavailable' );
}

# Given a point at a jump (no slope at sa = 0), when sa has a std_dev, then a function with one
# output gives an error; with sa exact the result is normal.
{
    my $e = dies(
        sub { Math::RiceMath::Teos10::rho_t( { value => 0, std_dev => 0.01 }, 10, 1000 ) } );
    ok( defined $e, 'one output with no output left gives an error' );
    my $r = Math::RiceMath::Teos10::rho_t( { value => 35, std_dev => 0 },
        { value => 10, std_dev => 0.01 }, 1000 );
    is( $r->{unavailable}, {}, 'exact sa away from the jump: nothing unavailable' );
    is( $r->{value},
        Math::RiceMath::Teos10::rho_t( 35, 10, 1000 ),
        'value has the bits of the plain call'
    );
}

# Given plain numbers, when called, then the result is a plain number and bad input throws a typed error.
{
    my $v = Math::RiceMath::Teos10::rho_t( 35, 10, 1000 );
    ok( !ref $v, 'plain result is a number' );
    my $e = dies( sub { Math::RiceMath::Teos10::rho_t( -1, 10, 1000 ) } );
    is( $e->field, 'sa', 'plain error names sa' );
}

done_testing();
1;
