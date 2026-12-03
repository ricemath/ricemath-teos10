package Math::RiceMath::Teos10::FFI;

use 5.020;
use strict;
use warnings;
use Cwd        qw(abs_path);
use File::Spec ();
use FFI::Platypus 2.00;
use Math::RiceMath::Teos10::Error ();

our $VERSION = '0.1.0';

my $DETAIL = 'Math::RiceMath::Teos10::FFI::Detail';
my $ERROR  = 'Math::RiceMath::Teos10::Error';
my %CLASS  = (
    1 => 'InvalidInput',
    2 => 'NoValue',
    3 => 'NoConvergence',
    4 => 'NullPointer',
    5 => 'Panic',
);
my ( $ffi, $kind_name );

sub _default_path {
    my $ext  = $^O eq 'darwin' ? 'dylib' : 'so';
    my $here = abs_path(__FILE__);
    my @dir  = File::Spec->splitdir( ( File::Spec->splitpath($here) )[1] );
    pop @dir while @dir && $dir[-1] eq q{};
    splice @dir, -5;
    return File::Spec->catfile( @dir, 'target', 'release', "libricemath_teos10_capi.$ext" );
}

sub library_path {
    my $env  = $ENV{RICEMATH_TEOS10_LIB};
    my $path = _default_path();
    return $env if defined $env && length $env && -f $env;
    return $path if -f $path;
    my $named = defined $env ? $env : 'unset';
    "${ERROR}::LibraryNotFound"->throw(
        status    => 0,
        kind      => 0,
        kind_name => 'library_not_found',
        field     => 'RICEMATH_TEOS10_LIB',
        reason    => "RICEMATH_TEOS10_LIB ($named) and $path are not a library file",
        position  => -1,
    );
    return;
}

sub ffi {
    return $ffi if $ffi;
    my $path = library_path();
    $ffi = FFI::Platypus->new( api => 2, lib => $path );
    $ffi->type( "record($DETAIL)*" => 'detail_t' );
    $kind_name = $ffi->function( rm_teos10_error_kind_name => ['int32'] => 'string' );
    return $ffi;
}

sub new_detail { return $DETAIL->new }

sub bind_function {
    my ( $c_name, $types, $out_type ) = @_;
    my $function = ffi()->function( $c_name => [ @{$types}, "$out_type*", 'detail_t' ] => 'int32' );
    return sub { return $function->call(@_) };
}

sub check {
    my ( $code, $detail ) = @_;
    return 1 if $code == 0;
    my $kind  = $code & 255;
    my $class = "${ERROR}::" . ( $CLASS{$kind} // 'UnknownError' );
    my %text  = map { $_ => ( $detail->$_ // q{} ) =~ s/\0.*//xmsr } qw(field reason);
    $class->throw(
        status    => $code,
        kind      => $kind,
        kind_name => $kind_name->call($code),
        position  => int( $code / 256 ) - 1,
        %text,
        map { $_ => $detail->$_ } qw(set expected found index expected_value found_value),
    );
    return;
}

package Math::RiceMath::Teos10::FFI::Detail;    ## no critic (Modules::ProhibitMultiplePackages) -- record class of the C detail struct
use FFI::Platypus::Record;

record_layout_1(
    int32         => 'code',
    uint32        => 'set',
    uint64        => 'expected',
    uint64        => 'found',
    uint64        => 'index',
    double        => 'expected_value',
    double        => 'found_value',
    'string(32)'  => 'field',
    'string(128)' => 'reason',
);

1;

__END__

=head1 NAME

Math::RiceMath::Teos10::FFI - internal FFI::Platypus plumbing of Math::RiceMath::Teos10

=head1 DESCRIPTION

Internal module. It finds the C library, makes the record of the C error detail
and turns a non-zero C status into an exception. The path is the value of
C<RICEMATH_TEOS10_LIB>, or else C<target/release/libricemath_teos10_capi.so>
(C<.dylib> on macOS) under the repository root. When neither names a file the
module throws C<Math::RiceMath::Teos10::Error::LibraryNotFound>.

=head1 FUNCTIONS

=over 4

=item library_path

Returns the path of the C library.

=item ffi

Returns the FFI::Platypus object, made on the first call.

=item new_detail

Returns a new zero filled detail record.

=item bind_function

Returns a code ref for a C function with the given argument types, an out type and a detail.

=item check

Throws the error class of a non-zero status with the fields of the detail record.

=back

=head1 LICENSE

MIT OR Apache-2.0

Copyright Kevin J. Rice.

=cut
