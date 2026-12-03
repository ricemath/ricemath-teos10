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

# One subclass per C kind, and the library lookup error.
for my $class (qw(InvalidInput NoValue NoConvergence NullPointer Panic UnknownError LibraryNotFound)) {
    no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- install classes by name
    @{ __PACKAGE__ . "::${class}::ISA" } = (__PACKAGE__);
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
    my $name = $self->{kind_name} // 'error';
    my $where = length( $self->{field} // q{} ) ? " (field $self->{field})" : q{};
    return "$name$where: " . ( $self->{reason} // q{} );
}

1;

__END__

=head1 NAME

Math::RiceMath::Teos10::Error - exception classes of Math::RiceMath::Teos10

=head1 DESCRIPTION

Every non-zero status of the C library is thrown as an object of one class. The
base class is C<Math::RiceMath::Teos10::Error>. The subclasses are
C<InvalidInput>, C<NoValue>, C<NoConvergence>, C<NullPointer>, C<Panic> and
C<UnknownError>, one for each C kind, and C<LibraryNotFound>. The object
stringifies to its message.

=head1 METHODS

=over 4

=item throw

Class method. Builds an object from the named arguments and dies with it.

=item new

Class method. Builds an object from the named arguments.

=item message

The text of the object when it is used as a string.

=item status

The full C status code. The C<kind> is its low byte; C<kind_name> names it.

=item field

The name of the core field, or an empty string. C<reason> is the error text.

=item position

The zero-based C argument position, or -1 when the status has none.

=item set

The bit set of the valid number fields: C<expected> (1), C<found> (2), C<index> (4),
C<expected_value> (8) and C<found_value> (16).

=back

=head1 LICENSE

MIT OR Apache-2.0

Copyright Kevin J. Rice.

=cut
