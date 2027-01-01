package Math::RiceMath::Teos10::Bulk;
use 5.020;
use strict;
use warnings;
use Carp                                 qw(croak);
use Exporter                             qw(import);
use FFI::Platypus::Buffer                qw(scalar_to_buffer buffer_to_scalar);
use Math::RiceMath::Teos10::FFI          ();
use Math::RiceMath::Teos10::Bulk::Record ();
our $VERSION = 'v0.1.2';
our @EXPORT_OK
    = qw(function_id input_count output_count stats_size call_stats stats_merge summary_merge);
my @SUMMARY        = qw(count failed mean m2 min_row min_value max_row max_value);
my $SUMMARY_FORMAT = 'Q Q d d Q d Q d';
my %CALL;

END { %CALL = () }

sub _call {
    my ( $name, $types, $result, @args ) = @_;
    $CALL{$name} //= Math::RiceMath::Teos10::FFI::ffi()
        ->function( "rm_teos10_bulk_$name" => $types => $result );
    return $CALL{$name}->call(@args);
}
sub function_id  { my ($name) = @_; return _call( 'function_id',  ['string'], 'sint64', $name ) }
sub input_count  { my ($id)   = @_; return _call( 'input_count',  ['uint32'], 'sint32', $id ) }
sub output_count { my ($id)   = @_; return _call( 'output_count', ['uint32'], 'sint32', $id ) }
sub stats_size   { return _call( 'stats_size', [], 'size_t' ) }

sub _check {
    my ($code) = @_;
    croak "bulk call failed (status $code)" if $code;
    return;
}

sub _buffer {
    my ( $self, $bytes ) = @_;
    push @{ $self->{keep} }, \$bytes;
    my ($pointer) = scalar_to_buffer($bytes);
    return $pointer;
}

sub _new_stats {
    my ($options) = @_;
    my $layout = Math::RiceMath::Teos10::Bulk::Record->new;
    croak 'statistics ABI size differs' if $layout->_ffi_record_size != stats_size();
    $layout->size( stats_size() );
    $layout->first_row( $options->{first_row} // 0 );
    my $self = bless { record => $layout, keep => [] }, __PACKAGE__;
    if ( my $limits = $options->{limits} ) {
        $layout->n_limits( scalar @{$limits} );
        $layout->limits( $self->_buffer( join q{}, map { pack 'd Q Q', $_, 0, 0 } @{$limits} ) )
            if @{$limits};
    }
    if ( my $hist = $options->{histogram} ) {
        croak 'histogram needs low, high and positive bin count'
            if @{$hist} != 3 || $hist->[2] < 1 || $hist->[2] != int $hist->[2];
        $layout->hist_low( $hist->[0] );
        $layout->hist_high( $hist->[1] );
        $layout->hist_bins( $hist->[2] );
        $layout->hist_counts( $self->_buffer( pack 'Q*', (0) x $hist->[2] ) );
    }
    if ( my $ids = $options->{groups} ) {
        my $count = 0;
        for my $id ( @{$ids} ) {
            croak 'group id must be a nonnegative integer'
                if $id < 0 || $id != int $id || $id > 4294967295;
            $count = $id + 1 if $id >= $count;
        }

        # A non-null pointer with zero length lets the C library reject a short id array.
        $layout->group_ids( $self->_buffer( pack 'L*', @{$ids}, 0 ) );
        $layout->n_group_ids( scalar @{$ids} );
        $layout->n_groups($count);
        $layout->groups( $self->_buffer( pack 'Q*', (0) x ( 8 * $count ) ) ) if $count;
    }
    return $self;
}

sub _columns {
    my ( $columns, $rows, $keep ) = @_;
    my @pointers;
    for my $column ( @{$columns} ) {
        croak 'columns must have equal lengths' if ref $column ne 'ARRAY' || @{$column} != $rows;
        my $bytes = pack 'd*', @{$column}, 0;
        push @{$keep}, \$bytes;
        my ($pointer) = scalar_to_buffer($bytes);
        push @pointers, $pointer;
    }
    return \@pointers;
}

sub call_stats {
    my ( $function, $inputs, $options ) = @_;
    $options //= {};
    $function = function_id($function) if $function !~ /\A[0-9]+\z/xms;
    croak 'unknown bulk function'      if $function < 0 || input_count($function) < 0;
    croak 'wrong input column count'
        if ref $inputs ne 'ARRAY' || @{$inputs} != input_count($function);
    croak 'input column must be an array reference' if ref $inputs->[0] ne 'ARRAY';
    my $rows  = scalar @{ $inputs->[0] };
    my $stats = $options->{stats}  // _new_stats($options);
    my $store = $options->{values} // 1;
    my @keep;
    my $in               = _columns( $inputs, $rows, \@keep );
    my $count            = output_count($function);
    my @outputs          = $store ? map { [ (0) x $rows ] } 1 .. $count  : ();
    my $out              = $store ? _columns( \@outputs, $rows, \@keep ) : undef;
    my $out_table        = pack 'J*', $out ? @{$out} : ();
    my ($out_pointer)    = scalar_to_buffer($out_table);
    my $status_bytes     = pack 'l*', (0) x ( $store ? ( $rows || 1 ) : 1 );
    my ($status_pointer) = scalar_to_buffer($status_bytes);
    my $layout           = $stats->{record};
    my ($pointer)        = scalar_to_buffer( ${$layout} );
    _check(
        _call(
            'call_stats',
            [ 'uint32', 'size_t', 'opaque[]', 'size_t', 'opaque', 'size_t', 'opaque', 'opaque' ],
            'sint32', $function, $rows, $in, scalar @{$in}, $store ? $out_pointer : undef, $count,
            $store ? $status_pointer : undef, $pointer
        )
    );
    my @status = unpack 'l*', $status_bytes;

    if ($store) {
        for my $i ( 0 .. $count - 1 ) {
            $outputs[$i] = [ unpack 'd*', buffer_to_scalar( $out->[$i], 8 * $rows ) ];
        }
    }
    return {
        outputs => $store ? \@outputs                     : undef,
        status  => $store ? [ @status[ 0 .. $rows - 1 ] ] : undef,
        stats   => $stats
    };
}

sub stats_merge {
    my ( $dst, $other ) = @_;
    my @pointers;
    for my $part ( $dst, $other ) {
        my ($p) = scalar_to_buffer( ${ $part->{record} } );
        push @pointers, $p;
    }
    _check( _call( 'stats_merge', [ 'opaque', 'opaque' ], 'sint32', @pointers ) );
    return $dst;
}

sub summary_merge {
    my ( $dst, $other ) = @_;
    my ( @bytes, @pointers );
    for my $s ( $dst, $other ) {
        push @bytes, pack $SUMMARY_FORMAT, map { $s->{$_} // 0 } @SUMMARY;
    }
    for my $bytes (@bytes) { my ($p) = scalar_to_buffer($bytes); push @pointers, $p }
    _check( _call( 'summary_merge', [ 'opaque', 'opaque' ], 'sint32', @pointers ) );
    my %summary;
    @summary{@SUMMARY} = unpack $SUMMARY_FORMAT, $bytes[0];
    return \%summary;
}
sub first_row { my ($self) = @_; return $self->{record}->first_row }

sub summary {
    my ($self) = @_;
    return { map { $_ => $self->{record}->$_ } @SUMMARY };
}

sub limits {
    my ($self) = @_;
    my $r      = $self->{record};
    my @values = unpack 'd Q Q' x $r->n_limits, buffer_to_scalar( $r->limits, 24 * $r->n_limits );
    my @limits;
    while (@values) {
        my %limit;
        @limit{qw(limit below at_or_above)} = splice @values, 0, 3;
        push @limits, \%limit;
    }
    return \@limits;
}

sub histogram {
    my ($self) = @_;
    my $r = $self->{record};
    return if !$r->hist_bins;
    return {
        low    => $r->hist_low,
        high   => $r->hist_high,
        below  => $r->hist_below,
        above  => $r->hist_above,
        counts => [ unpack 'Q*', buffer_to_scalar( $r->hist_counts, 8 * $r->hist_bins ) ]
    };
}

sub groups {
    my ($self) = @_;
    my $r      = $self->{record};
    my $bytes  = buffer_to_scalar( $r->groups, 64 * $r->n_groups );
    my @groups;
    for my $i ( 0 .. $r->n_groups - 1 ) {
        my %s;
        @s{@SUMMARY} = unpack $SUMMARY_FORMAT, substr $bytes, 64 * $i, 64;
        push @groups, \%s;
    }
    return \@groups;
}
1;
__END__
=head1 NAME

Math::RiceMath::Teos10::Bulk - bulk calls and statistics through the C library

=head1 SYNOPSIS

    use Math::RiceMath::Teos10::Bulk qw(function_id call_stats);
    my $result = call_stats(function_id('rho'), [[35], [10], [1000]]);
    my $summary = $result->{stats}->summary;

=head1 DESCRIPTION

Optional exports: C<function_id(name)>, C<input_count(id)>, C<output_count(id)>,
C<stats_size()>, C<call_stats(id_or_name, columns, options)>, C<stats_merge(dst, other)>
and C<summary_merge(dst, other)>. Unknown metadata returns -1. Call errors throw an
exception with the C status. Failed rows have nonzero status and NaN results.

C<call_stats> returns a hash with C<outputs> (column array references), C<status>
and C<stats>. Options are C<limits> (numbers), C<histogram> ([low, high, bins]),
C<groups> (nonnegative integer group ids for the whole file), C<first_row>,
C<values> (zero omits stored outputs and status) and C<stats> (continue an existing object).
The object owns all C buffers and offers C<first_row>, C<summary>, C<limits>,
C<histogram> and C<groups>. Summary fields are count, failed, mean, m2,
min_row, min_value, max_row and max_value. Variance is m2 / (count - 1) for count > 1.
A histogram gives low, high, below, above and counts; limits give limit, below and
at_or_above. Empty summaries have zero count; their extrema have no meaning.

C<stats_merge> changes and returns dst. It rejects incompatible limits, histogram
or groups without changing dst. C<summary_merge> returns a new summary hash and
leaves its arguments unchanged. All calculations and merges run in the C library.
Only plain f64 columns are accepted; uncertain inputs are not supported.

=head1 LICENSE

MIT OR Apache-2.0 (c) Kevin J. Rice.

=cut
