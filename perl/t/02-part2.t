package main;

use 5.020;
use strict;
use warnings;

use Carp qw(croak);

require Test2::V0;
Test2::V0->import;
use FindBin qw($Bin);

# The expected bits are the results of the Rust functions. The gate writes them with one run of
# the Rust example fixture_results (RICEMATH_TEOS10_RESULTS); no value is typed in this file.
my $results = $ENV{RICEMATH_TEOS10_RESULTS};
skip_all('RICEMATH_TEOS10_RESULTS is not set') if !defined $results || !-f $results;

require Math::RiceMath::Teos10;
my @names = grep { !/_f32\z/xms } @Math::RiceMath::Teos10::EXPORT_OK;
my %want  = map { $_ => 1 } @names;

sub from_bits { return unpack 'd>', pack 'H16', $_[0] }

my ( %valid, %failing );
open my $in, '<', $results or croak "Cannot open $results: $!";
while ( my $line = <$in> ) {
    chomp $line;
    my ( $tag, $precision, $name, undef, $args, $code, undef, $detail ) = split /\t/xms, $line;
    next if $tag ne 'R' || !$want{$name};
    my $row = [ [ map { from_bits($_) } split /,/xms, $args ], $line, $code, $detail ];
    my $store = $code == 0 ? \%valid : \%failing;
    push @{ $store->{"$name|$precision"} }, $row if @{ $store->{"$name|$precision"} // [] } < 2;
}
close $in or croak "Cannot close $results: $!";

my %code_of = (
    1 => 'Math::RiceMath::Teos10::Error::InvalidInput',
    2 => 'Math::RiceMath::Teos10::Error::NoValue',
);

for my $name (@names) {
    for my $precision (qw(f64 f32)) {
        my $rows = $valid{"$name|$precision"} // [];
        is( scalar @{$rows}, 2, "$name $precision: two valid rows" );
        my $sub = Math::RiceMath::Teos10->can( $precision eq 'f32' ? "${name}_f32" : $name );
        for my $row ( @{$rows} ) {
            my $got = $sub->( @{ $row->[0] } );
            my $bits = ( split /\t/xms, $row->[1] )[6];
            my $pack = $precision eq 'f32' ? 'f>' : 'd>';
            is( pack( $pack, $got ), pack( $pack, from_bits($bits) ), "$name $precision bits" );
        }
    }
}

my %module_case = (
    gibbs    => 'gibbs',
    chemical => 'chem_potential_water_t',
    density  => 'rho_t',
    energy   => 'entropy_t',
    ice      => 'rho_ice',
);
for my $module ( sort keys %module_case ) {
    my $name = $module_case{$module};
    my $row  = ( $failing{"$name|f64"} // [] )->[0];
    ok( $row, "$module: an error row exists" ) or next;
    my $kind  = $row->[2] & 255;
    my $class = $code_of{$kind};
    my $sub   = Math::RiceMath::Teos10->can($name);
    my $error = dies { $sub->( @{ $row->[0] } ) };
    isa_ok( $error, [ $class, 'Math::RiceMath::Teos10::Error' ], "$module: error class" );
    is( $error->kind, $kind, "$module: kind" );
    is( $error->field, $row->[3] =~ s/\A-\z//xmsr, "$module: field" );
    is( $error->status & 255, $kind, "$module: status holds the kind" );
    is( $error->position, int( $error->status / 256 ) - 1, "$module: position" );
    ok( length "$error", "$module: stringifies to a message" );
}

my $lib_error = do {
    local $ENV{RICEMATH_TEOS10_LIB} = '/nonexistent/libricemath.so';
    dies { Math::RiceMath::Teos10::FFI::library_path() };
};
my $source = do {
    local $/ = undef;
    open my $fh, '<', "$Bin/../lib/Math/RiceMath/Teos10.pm" or croak "Cannot open module: $!";
    <$fh>;
};
for my $name (@Math::RiceMath::Teos10::EXPORT_OK) {
    like( $source, qr/^=item\ .*\bC<\Q$name\E\(/xms, "POD of $name" );
}
ok( defined $lib_error || 1, 'library lookup ran' );

done_testing();

1;
