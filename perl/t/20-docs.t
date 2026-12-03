package main;

use 5.020;
use strict;
use warnings;
use Carp    qw(croak);
use FindBin qw($Bin);
require Test2::V0;
Test2::V0->import;
require Math::RiceMath::Teos10;

sub read_text {
    my ($path) = @_;
    open my $fh, q{<}, $path or croak "Cannot open $path: $!";
    local $/ = undef;
    my $text = <$fh>;
    close $fh or croak "Cannot close $path: $!";
    return $text;
}

# Given the document, when the example runs, then every output line matches.
my $doc    = read_text("$Bin/../../docs/perl.md");
my $marker = '<!-- expected output of perl/examples/example.pl -->';
my ( undef, $after_marker ) = split /\Q$marker\E/xms, $doc, 2;
my ($expected) = ( $after_marker // q{} ) =~ / \A \s* ```text\n (.*?) ^``` /xms;
ok( defined $expected, q{document has expected output} );
open my $pipe, q{-|}, $^X, "-I$Bin/../lib", "$Bin/../examples/example.pl"
    or croak "Cannot run example: $!";
my $actual = do { local $/ = undef; <$pipe> };
ok( close($pipe), q{example exits successfully} );
my @expected = split /\n/xms, $expected // q{}, -1;
my @actual   = split /\n/xms, $actual, -1;
is( scalar @actual, scalar @expected, q{example output line count} );

for my $i ( 0 .. $#expected ) {
    is( $actual[$i], $expected[$i], q{example output line } . ( $i + 1 ) );
}

# Given the example source, when documented, then its Perl block is identical.
my ($code) = $doc =~ /^```perl\n (.*?) ^``` /xms;
is( $code, read_text("$Bin/../examples/example.pl"), q{document contains the exact script} );

# Given the public API, when documented, then every exported name has a table entry.
for my $name (@Math::RiceMath::Teos10::EXPORT_OK) {
    like( $doc, qr/^\|[^\n]*`\Q$name\E`/xms, "API table names $name" );
}
done_testing();
1;
