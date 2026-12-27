package main;

use 5.020;
use strict;
use warnings;
use Carp    qw(croak);
use FindBin qw($Bin);
require Test2::V0;
Test2::V0->import;

# Given the distribution LICENSE file, when read, then it carries the full Apache 2.0 text.
my $licence = "$Bin/../LICENSE";
ok( -f $licence, q{LICENSE exists in the distribution} );
open my $fh, q{<}, $licence or croak "Cannot read $licence: $!";
my $text = do { local $/ = undef; <$fh> };
close $fh or croak "Cannot close $licence: $!";
my $heading = q{TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION};
ok( index( $text, $heading ) >= 0, q{LICENSE has the Apache terms heading} );
like(
    $text,
    qr{^Permission [ ] is [ ] hereby [ ] granted, [ ] free [ ] of [ ] charge,}xms,
    q{LICENSE has the MIT permission text}
);
unlike(
    $text,
    qr{apache[.]org/licenses/LICENSE-2[.]0[.]txt}xms,
    q{LICENSE has no pointer in place of the Apache text}
);

done_testing();
1;
