package main;

use 5.020;
use strict;
use warnings;

use Carp qw(croak);

require Test2::V0;
Test2::V0->import;
use File::Find qw(find);
require version;
use FindBin qw($Bin);

my $dist = "$Bin/..";

my $loaded = eval { require Math::RiceMath::Teos10; 1; };
ok( $loaded, 'module loads' );

open my $manifest, '<', "$dist/MANIFEST" or croak "Cannot open MANIFEST: $!";
my @listed = <$manifest>;
chomp @listed;
close $manifest or croak "Cannot close MANIFEST: $!";

my $meta_file  = qr{META [.] (?: yml | json )}xms;
my $my_meta    = qr{MYMETA [.] .*}xms;
my $build_file = qr{Makefile [.]? o?l?d? | pm_to_blib | blib/ .*}xms;
my $generated  = qr{\A (?: $meta_file | $my_meta | $build_file ) \z}xms;
@listed = sort grep { $_ !~ $generated } map { s/\s.*\z//xmsr } @listed;
my @actual;
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if !-f $File::Find::name;
            my $relative = substr $File::Find::name, length($dist) + 1;
            return if $relative =~ $generated;
            push @actual, $relative;
        },
    },
    $dist,
);
is( \@listed, [ sort @actual ], 'MANIFEST lists every distribution file exactly once' );
for my $file (@listed) {
    ok( -f "$dist/$file", "MANIFEST entry exists: $file" );
}

if ( -f "$dist/../Cargo.toml" ) {
    open my $cargo, '<', "$dist/../Cargo.toml" or croak "Cannot open Cargo.toml: $!";
    my $version;
    while ( my $line = <$cargo> ) {
        if ( $line =~ /\A version \s* = \s* "([^"]+)" /xms ) {
            $version = $1;
            last;
        }
    }
    close $cargo or croak "Cannot close Cargo.toml: $!";
    ok( defined $version, 'Cargo package version is present' );
    is( $Math::RiceMath::Teos10::VERSION =~ s/\A v//xmsr,
        $version, 'Perl version matches Cargo package version' );
}
else {
    note('Cargo.toml is not present: version check skipped');
}
ok( version::is_strict($Math::RiceMath::Teos10::VERSION), 'Perl version is strict' );

done_testing();

1;
