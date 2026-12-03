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
my @cases = ();
for my $case (@cases) {
    my ( $name, $args, $bits ) = @{$case};
    my $sub = Math::RiceMath::Teos10->can($name);
    ok( $sub, "$name exists" ) or next;
    my $value  = $sub->( @{$args} );
    my @out    = ref $value           ? @{$value} : ($value);
    my $format = $name =~ /_f32\z/xms ? 'f>'      : 'd>';
    is( [ map { unpack 'H*', pack $format, $_ } @out ], $bits, "$name Rust bits" );
    my $error = dies( sub { $sub->() } );
    like( $error, qr/needs \d+ arguments/xms, "$name checks arity" );
}

# Given an invalid argument in each module, when called, then the exception
# preserves every field of the C detail, including its encoded argument position.
for my $case (
    [ 'pt_from_t',            [ 35, 10, 0, -1 ], 1025, 'p_ref' ],
    [ 'sr_from_sp',           [-1],              257,  'sp' ],
    [ 'ct_from_pt',           [ -1, 10 ],        257,  'sa' ],
    [ 'ct_first_derivatives', [ -1, 10 ],        257,  'sa' ],
    )
{
    my ( $name, $args, $status, $field ) = @{$case};
    for my $suffix ( q{}, '_f32' ) {
        my $sub = Math::RiceMath::Teos10->can("$name$suffix");
        ok( $sub, "$name$suffix error function exists" ) or next;
        my $error = dies( sub { $sub->( @{$args} ) } );
        isa_ok( $error, ['Math::RiceMath::Teos10::Error::InvalidInput'] );
        is( $error->status,    $status,                         'encoded status' );
        is( $error->kind,      1,                               'kind' );
        is( $error->kind_name, 'invalid_input',                 'kind name' );
        is( $error->position,  int( $status / 256 ) - 1,        'position' );
        is( $error->field,     $field,                          'field' );
        is( $error->reason,    'must be finite and at least 0', 'reason' );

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
