package main;

use 5.020;
use strict;
use warnings;
use Carp         qw(croak);
use File::Find   qw(find);
use File::Temp   qw(tempfile);
use FindBin      qw($Bin);
use Pod::Checker ();
use lib "$Bin/../lib";
require Test2::V0;
Test2::V0->import;
require Math::RiceMath::Teos10;

sub read_text {
    my ($path) = @_;
    open my $fh, '<', $path or croak "Cannot open $path: $!";
    local $/ = undef;
    my $text = <$fh>;
    close $fh or croak "Cannot close $path: $!";
    return $text;
}

# Given all library modules, when Pod::Checker parses them, then none has errors or warnings.
my @modules;
find( { no_chdir => 1, wanted => sub { push @modules, $File::Find::name if /[.]pm\z/xms } },
    "$Bin/../lib" );
ok( scalar @modules, 'library modules found' );
for my $path ( sort @modules ) {
    my $checker = Pod::Checker->new( -warnings => 2 );
    $checker->parse_from_file($path);
    is( $checker->num_errors,   0, "no POD errors: $path" );
    is( $checker->num_warnings, 0, "no POD warnings: $path" );
}

# Given the main POD, when checked, then CPAN sections are present in order.
my ( undef, $pod ) = split /\n__END__\n/xms, read_text("$Bin/../lib/Math/RiceMath/Teos10.pm"), 2;
$pod //= q{};
my @sections = $pod =~ /^=head1\s+([^\n]+)/xmsg;
is( \@sections,
    [   'NAME',                      'VERSION',  'SYNOPSIS',  'DESCRIPTION',
        'INSTALLATION',              'EXPORTS',  'FUNCTIONS', 'ERRORS',
        'NUMBER TYPES AND ACCURACY', 'SEE ALSO', 'SUPPORT',   'AUTHOR',
        'COPYRIGHT AND LICENSE'
    ],
    '13 CPAN sections in order'
);
like( $pod, qr{https://justanyone[.]com}xms, 'copyright holder home page' );

# Given each export, when its head2 section is read, then it has documentation.
for my $name (@Math::RiceMath::Teos10::EXPORT_OK) {
    my ($body) = $pod =~ /^=head2[^\n]*\b\Q$name\E\b[^\n]*\n(.*?)(?=^=head[12]|^=cut|\z)/xms;
    like( $body // q{}, qr/\S/xms, "nonempty POD for $name" );
}

# Given Changes, when read, then it names the current version with or without v.
my $version = $Math::RiceMath::Teos10::VERSION =~ s/\Av//xmsr;
like(
    read_text("$Bin/../Changes"),
    qr/^v?\Q$version\E(?:\s|\z)/xms,
    'Changes names current version'
);

# Given SYNOPSIS, when extracted, then it contains a complete example with real calls.
my ($synopsis) = $pod =~ /^=head1[ ]SYNOPSIS\n(.*?)(?=^=head1)/xms;
my $code = join q{}, ( ( $synopsis // q{} ) =~ /^[ ]{4}([^\n]*\n)/xmsg );
like( $code, qr/use\s+strict\s*;/xms,                     'SYNOPSIS uses strict' );
like( $code, qr/use\s+warnings\s*;/xms,                   'SYNOPSIS uses warnings' );
like( $code, qr/use\s+Math::RiceMath::Teos10\s+qw[(]/xms, 'SYNOPSIS imports functions' );
my @calls = grep { $code =~ /\b\Q$_\E\s*[(]/xms } @Math::RiceMath::Teos10::EXPORT_OK;
cmp_ok( scalar @calls, '>=', 2, 'SYNOPSIS calls representative functions' );
unlike( $code, qr/\$VERSION/xms, 'SYNOPSIS does not merely print VERSION' );
my $path  = eval { Math::RiceMath::Teos10::FFI::library_path() };
my $error = $@;

SKIP: {
    if (   !defined $path
        && !length( $ENV{RICEMATH_TEOS10_LIB} // q{} )
        && ref $error
        && $error->isa('Math::RiceMath::Teos10::Error::LibraryNotFound') )
    {
        skip( 'no native library on this machine', 3 );
    }
    else {
        ok( defined $path, 'native library is available' );
        my ( $fh, $file ) = tempfile( SUFFIX => '.pl', UNLINK => 1 );
        print {$fh} $code or croak "Cannot write SYNOPSIS: $!";
        close $fh         or croak "Cannot close SYNOPSIS: $!";
        open my $pipe, '-|', $^X, "-I$Bin/../lib", $file or croak "Cannot run SYNOPSIS: $!";
        my $output = do { local $/ = undef; <$pipe> };
        ok( close($pipe), 'SYNOPSIS exits successfully' );
        like( $output // q{}, qr/\S/xms, 'SYNOPSIS prints results' );
    }
}
done_testing();
1;
