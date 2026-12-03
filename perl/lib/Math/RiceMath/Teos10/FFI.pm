package Math::RiceMath::Teos10::FFI;

use 5.020;
use strict;
use warnings;
use Cwd                           qw(abs_path);
use File::Spec                    ();
use Math::RiceMath::Teos10::Error ();

our $VERSION = '0.1.0';

my $DETAIL = 'Math::RiceMath::Teos10::FFI::Detail';
my $ERROR  = 'Math::RiceMath::Teos10::Error';
my @CLASS  = ( q{}, qw(InvalidInput NoValue NoConvergence NullPointer Panic) );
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
    return $env  if defined $env && length $env && -f $env;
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
    require FFI::Platypus;
    FFI::Platypus->VERSION('2.00');
    $DETAIL->layout;
    $ffi = FFI::Platypus->new( api => 2, lib => $path );
    $ffi->type( "record($DETAIL)*" => 'detail_t' );
    $kind_name = $ffi->function( rm_teos10_error_kind_name => ['sint32'] => 'string' );
    return $ffi;
}

sub new_detail { ffi(); return $DETAIL->new }

sub bind_function {
    my ( $c_name, $types, $out_type, $outputs ) = @_;
    $outputs //= 1;
    my $pointer = $outputs == 1 ? "$out_type*" : "${out_type}[$outputs]";
    my $function
        = ffi()->function( $c_name => [ @{$types}, $pointer, 'detail_t' ] => 'sint32' );
    return sub { return $function->call(@_) };
}

sub check {
    my ( $code, $detail ) = @_;
    return 1 if $code == 0;
    my $kind  = $code & 255;
    my $class = "${ERROR}::" . ( $CLASS[$kind] || 'UnknownError' );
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

sub layout {
    require FFI::Platypus::Record;
    FFI::Platypus::Record->import('record_layout_1');
    record_layout_1(
        sint32        => 'code',
        uint32        => 'set',
        uint64        => 'expected',
        uint64        => 'found',
        uint64        => 'index',
        double        => 'expected_value',
        double        => 'found_value',
        'string(32)'  => 'field',
        'string(128)' => 'reason',
    );
    return;
}

1;

__END__

=head1 NAME

Math::RiceMath::Teos10::FFI - internal FFI::Platypus plumbing of Math::RiceMath::Teos10

=head1 DESCRIPTION

Internal module. Finds the C library (C<RICEMATH_TEOS10_LIB>, else
C<target/release/libricemath_teos10_capi.so> under the repository root; none
throws C<Math::RiceMath::Teos10::Error::LibraryNotFound>) and turns a non-zero C
status into an exception.

=head1 LICENSE

MIT OR Apache-2.0 (c) Kevin J. Rice.

=cut
