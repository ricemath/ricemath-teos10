package Math::RiceMath::Teos10::Bulk::Record;
use 5.020;
use strict;
use warnings;
use FFI::Platypus::Record;
our $VERSION = 'v0.1.2';

# The nested C summary is flattened here; all its fields have eight-byte alignment.
record_layout_1(
    size_t => 'size',
    uint64 => 'first_row',
    uint64 => 'count',
    uint64 => 'failed',
    double => 'mean',
    double => 'm2',
    uint64 => 'min_row',
    double => 'min_value',
    uint64 => 'max_row',
    double => 'max_value',
    opaque => 'limits',
    size_t => 'n_limits',
    double => 'hist_low',
    double => 'hist_high',
    opaque => 'hist_counts',
    size_t => 'hist_bins',
    uint64 => 'hist_below',
    uint64 => 'hist_above',
    opaque => 'group_ids',
    size_t => 'n_group_ids',
    opaque => 'groups',
    size_t => 'n_groups',
);
1;
__END__
=head1 NAME

Math::RiceMath::Teos10::Bulk::Record - internal C bulk statistics record

=head1 DESCRIPTION

The FFI layout of C<rm_teos10_bulk_stats>. The bulk module owns the pointed-to buffers.

=head1 LICENSE

MIT OR Apache-2.0 (c) Kevin J. Rice.

=cut
