use 5.020;
use strict;
use warnings;

use Test2::V0;
use File::Find qw(find);
use FindBin qw($Bin);

my $dist = "$Bin/..";

ok( lives { require Math::RiceMath::Teos10; }, 'module loads' );

open my $manifest, '<', "$dist/MANIFEST" or die "Cannot open MANIFEST: $!";
my @listed = sort map { chomp; $_ } <$manifest>;
close $manifest or die "Cannot close MANIFEST: $!";

my @actual;
find(
    {
        no_chdir => 1,
        wanted   => sub {
            return if !-f $File::Find::name;
            my $relative = substr $File::Find::name, length($dist) + 1;
            push @actual, $relative;
        },
    },
    $dist,
);
is( \@listed, [ sort @actual ], 'MANIFEST lists every distribution file exactly once' );
for my $file (@listed) {
    ok( -f "$dist/$file", "MANIFEST entry exists: $file" );
}

open my $cargo, '<', "$dist/../Cargo.toml" or die "Cannot open Cargo.toml: $!";
my $version;
while ( my $line = <$cargo> ) {
    if ( $line =~ /\A version \s* = \s* "([^"]+)" /xms ) {
        $version = $1;
        last;
    }
}
close $cargo or die "Cannot close Cargo.toml: $!";
ok( defined $version, 'Cargo package version is present' );
is( $Math::RiceMath::Teos10::VERSION, $version, 'Perl version matches Cargo package version' );

done_testing;
