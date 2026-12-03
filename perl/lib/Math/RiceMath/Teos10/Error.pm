package Math::RiceMath::Teos10::Error;

use 5.020;
use strict;
use warnings;
use Carp qw(croak);

use overload
    q{""}    => sub { $_[0]->message },
    fallback => 1;

our $VERSION = '0.1.0';

my @FIELDS = qw(status kind kind_name field reason position
    set expected found index expected_value found_value);

for my $name (@FIELDS) {
    my $accessor = sub { return $_[0]{$name} };
    no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- install accessors by name
    *{ __PACKAGE__ . "::$name" } = $accessor;
}

sub new {
    my ( $class, %args ) = @_;
    return bless {%args}, $class;
}

sub throw {
    my ( $class, %args ) = @_;
    croak( $class->new(%args) );
}

sub message {
    my ($self) = @_;
    my $text = $self->{reason} // q{};
    my $name = $self->{kind_name} // 'error';
    my $where = length( $self->{field} // q{} ) ? " (field $self->{field})" : q{};
    return "$name$where: $text";
}

package Math::RiceMath::Teos10::Error::InvalidInput;    ## no critic (Modules::ProhibitMultiplePackages) -- one class per C kind
use parent -norequire, 'Math::RiceMath::Teos10::Error';

package Math::RiceMath::Teos10::Error::NoValue;    ## no critic (Modules::ProhibitMultiplePackages) -- one class per C kind
use parent -norequire, 'Math::RiceMath::Teos10::Error';

package Math::RiceMath::Teos10::Error::NoConvergence;    ## no critic (Modules::ProhibitMultiplePackages) -- one class per C kind
use parent -norequire, 'Math::RiceMath::Teos10::Error';

package Math::RiceMath::Teos10::Error::NullPointer;    ## no critic (Modules::ProhibitMultiplePackages) -- one class per C kind
use parent -norequire, 'Math::RiceMath::Teos10::Error';

package Math::RiceMath::Teos10::Error::Panic;    ## no critic (Modules::ProhibitMultiplePackages) -- one class per C kind
use parent -norequire, 'Math::RiceMath::Teos10::Error';

package Math::RiceMath::Teos10::Error::UnknownError;    ## no critic (Modules::ProhibitMultiplePackages) -- one class per C kind
use parent -norequire, 'Math::RiceMath::Teos10::Error';

package Math::RiceMath::Teos10::Error::LibraryNotFound;    ## no critic (Modules::ProhibitMultiplePackages) -- library lookup error
use parent -norequire, 'Math::RiceMath::Teos10::Error';

1;

__END__

=head1 NAME

Math::RiceMath::Teos10::Error - exception classes of Math::RiceMath::Teos10

=head1 SYNOPSIS

    use Math::RiceMath::Teos10 qw(rho_t);
    my $rho = eval { rho_t( -1, 10, 100 ) };
    if ( my $e = $@ ) {
        print $e->kind_name, ' ', $e->field, "\n" if ref $e;
    }

=head1 DESCRIPTION

Every non-zero status of the C library is thrown as an object of one class. The
base class is C<Math::RiceMath::Teos10::Error>. The subclasses are
C<InvalidInput>, C<NoValue>, C<NoConvergence>, C<NullPointer>, C<Panic> and
C<UnknownError>, one for each C kind, and C<LibraryNotFound>. The object
stringifies to its message.

=head1 METHODS

=head2 throw

Class method. Builds an object from the named arguments and dies with it.

=head2 new

Class method. Builds an object from the named arguments.

=head2 message

The text that the object has when it is used as a string.

=head2 status

The full C status code.

=head2 kind

The C kind: the low byte of the status.

=head2 kind_name

The name of the kind, such as C<invalid_input>.

=head2 field

The name of the core field. It is an empty string when no field applies.

=head2 reason

The error text of the core or of the C boundary.

=head2 position

The zero-based C argument position, or -1 when the status has none.

=head2 set

The bit set that tells which number fields are valid.

=head2 expected

Valid when the set bit 1 is on.

=head2 found

Valid when the set bit 2 is on.

=head2 index

Valid when the set bit 4 is on.

=head2 expected_value

Valid when the set bit 8 is on.

=head2 found_value

Valid when the set bit 16 is on.

=head1 LICENSE

MIT OR Apache-2.0

Copyright Kevin J. Rice.

=cut
