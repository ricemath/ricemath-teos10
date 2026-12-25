package Math::RiceMath::Teos10::Uncertain;

use 5.020;
use strict;
use warnings;
use Carp                          qw(carp croak);
use Scalar::Util                  qw(blessed reftype);
use Math::RiceMath::Teos10::Error ();
use Math::RiceMath::Teos10::FFI   ();

our $VERSION = 'v0.1.2';

# True when one argument is a record or another reference: the plain path stops here.
sub wanted {
    my @args = @_;
    for my $arg (@args) {
        return 1 if ref $arg;
    }
    return 0;
}

sub _refuse {
    my ( $name, $position, $text ) = @_;
    "Math::RiceMath::Teos10::Error::InvalidInput"->throw(
        status    => 1 + 256 * ( $position + 1 ),
        kind      => 1,
        kind_name => 'invalid_input',
        field     => $name,
        position  => $position,
        reason    => $text,
        map { $_ => 0 } qw(set expected found index expected_value found_value),
    );
    return;
}

# Split the arguments into order arguments (kept as they are), values and std_devs.
sub _split {
    my ( $names, $orders, $args ) = @_;
    my ( @lead, @value, @std );
    for my $i ( 0 .. $#{$args} ) {
        my $arg = $args->[$i];
        if ( $orders->{ $names->[$i] } ) {
            push @lead, $arg;
            next;
        }
        if ( !ref $arg ) {
            push @value, $arg;
            push @std,   0;
            next;
        }
        if ( blessed $arg && ref($arg) =~ /Uncertain/xms ) {
            _refuse( $names->[$i], $i,
                'an Uncertain object loses its correlations: pass { value => ..., std_dev => ... } records'
            );
        }
        if ( reftype($arg) ne 'HASH' || !exists $arg->{value} || ref $arg->{value} ) {
            _refuse( $names->[$i], $i, 'must be a number or { value => ..., std_dev => ... }' );
        }
        push @value, $arg->{value};
        push @std,   $arg->{std_dev} // 0;
    }
    return ( \@lead, \@value, \@std );
}

sub call {
    my ($spec) = @_;
    my ( $c_name, $float, $names, $orders, $outputs, $args )
        = @{$spec}{qw(c_name float names orders outputs args)};
    my ( $lead, $value, $std ) = _split( $names, $orders, $args );
    my $n     = scalar @{$value};
    my $m     = $outputs;
    my @types = (
        ( ('uint32') x scalar @{$lead} ),
        "$float\[$n]", "$float\[$n]", 'opaque',
        "$float\[$m]", "$float\[$m]", "sint32[$m]", "$float\[" . ( $n * $m ) . ']', 'detail_t'
    );
    my $function = Math::RiceMath::Teos10::FFI::ffi()->function( $c_name => \@types => 'sint32' );
    my $detail   = Math::RiceMath::Teos10::FFI::new_detail();
    my ( @out, @out_std, @note, @grad ) = ();
    @out  = @out_std = (0) x $m;
    @note = (0) x $m;
    @grad = (0) x ( $n * $m );
    my @in_value = @{$value};
    my @in_std   = @{$std};
    my $code
        = $function->call( @{$lead}, \@in_value, \@in_std, undef, \@out, \@out_std, \@note, \@grad,
        $detail );
    Math::RiceMath::Teos10::FFI::check( $code, $detail );
    return _result(
        {   m       => $m,
            n       => $n,
            names   => $names,
            orders  => $orders,
            out     => \@out,
            out_std => \@out_std,
            note    => \@note,
            grad    => \@grad,
        }
    );
}

sub _result {
    my ($r) = @_;
    my ( $m, $n, $names, $orders, $out, $out_std, $note, $grad )
        = @{$r}{qw(m n names orders out out_std note grad)};
    my @real = grep { !$orders->{$_} } @{$names};
    my ( %unavailable, @warn );
    my @label = $m == 1 ? ('value') : ( 0 .. $m - 1 );
    for my $k ( 0 .. $m - 1 ) {
        my $code = $note->[$k];
        next if !$code;
        my $kind = $code & 255;
        my $pos  = ( $code >> 8 ) - 1;
        my $text
            = $kind == 2
            ? 'std_dev is unavailable: the result jumps near this point'
            : 'near_limit';
        if ( $kind == 2 ) {
            $text .= ' (' . $real[$pos] . ')' if $pos >= 0 && defined $real[$pos];
            $unavailable{ $label[$k] } = $text;
            $out->[$k]                 = undef;
            $out_std->[$k]             = undef;
            next;
        }
        push @warn, 'near_limit' . ( $pos >= 0 && defined $real[$pos] ? ": $real[$pos]" : q{} );
    }
    my %seen;
    carp($_) for grep { !$seen{$_}++ } @warn;
    my @rows;
    for my $k ( 0 .. $m - 1 ) {
        push @rows, [ @{$grad}[ $k * $n .. $k * $n + $n - 1 ] ];
    }
    for my $k ( keys %unavailable ) {
        my $i = $k eq 'value' ? 0 : $k;
        $rows[$i] = undef;
    }
    return {
        value       => $m == 1 ? $out->[0]     : $out,
        std_dev     => $m == 1 ? $out_std->[0] : $out_std,
        gradient    => $m == 1 ? $rows[0]      : \@rows,
        warnings    => \@warn,
        unavailable => \%unavailable,
    };
}

1;

__END__

=head1 NAME

Math::RiceMath::Teos10::Uncertain - internal uncertain-number path of Math::RiceMath::Teos10

=head1 DESCRIPTION

Internal module. A function of C<Math::RiceMath::Teos10> calls it only when an argument is a
reference. It calls the C<_propagate> function of the C library; it has no formulas. The result is a
hash reference with C<value>, C<std_dev>, C<gradient>, C<warnings> and C<unavailable>. A function
with several results gives lists. An unavailable result is C<undef> and C<unavailable> maps its
name (C<value>, or the index 0, 1, ... for several results) to the reason. A near_limit note calls
C<carp>. All results unavailable throws an error from the core.

=head1 LICENSE

MIT OR Apache-2.0 (c) Kevin J. Rice.

=cut
