package Math::RiceMath::Teos10;

use 5.020;
use strict;
use warnings;
use Exporter qw(import);

our $VERSION   = '0.1.0';
our @EXPORT_OK = ();

1;

__END__

=head1 NAME

Math::RiceMath::Teos10 - TEOS-10 seawater thermodynamics through the RiceMath C library

=head1 SYNOPSIS

    use Math::RiceMath::Teos10 ();

=head1 DESCRIPTION

This distribution provides the Perl binding scaffold for the RiceMath TEOS-10 C library.
The binding uses FFI::Platypus 2.x. Functions are added to the optional export list
by the function binding modules.

=head1 LICENSE

MIT OR Apache-2.0

Copyright Kevin J. Rice.

=cut
