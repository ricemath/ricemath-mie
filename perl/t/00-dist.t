package main;

use strict;
use warnings;

require Test2::V0;
Test2::V0->import;
use Carp       qw(croak);
use Cwd        qw(abs_path);
use File::Find qw(find);
use File::Spec;
use FindBin;
use Math::RiceMath::Mie ();

my $dist = abs_path( File::Spec->catdir( $FindBin::Bin, '..' ) );

sub read_lines {
    my ($path) = @_;
    open my $handle, '<', $path or croak "Cannot open $path: $!";
    my @lines = <$handle>;
    close $handle or croak "Cannot close $path: $!";
    chomp @lines;
    return @lines;
}

my @manifest = read_lines( File::Spec->catfile( $dist, 'MANIFEST' ) );
my @files;
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if !-f $File::Find::name;
            push @files, File::Spec->abs2rel( $File::Find::name, $dist );
        },
    },
    $dist
);

is( [ sort @manifest ], [ sort @files ], 'MANIFEST lists every distribution file exactly once' );
for my $file (@manifest) {
    ok( -f File::Spec->catfile( $dist, $file ), "Manifest entry exists: $file" );
}

my @cargo = read_lines( File::Spec->catfile( $dist, '..', 'Cargo.toml' ) );
my ($version) = map { /^version\s*=\s*"([^"]+)"/xms ? $1 : () } @cargo;
is( $Math::RiceMath::Mie::VERSION,          $version, 'Perl and Cargo versions agree' );
is( scalar @Math::RiceMath::Mie::EXPORT_OK, 44,       'The binding exports both precisions' );
ok( Math::RiceMath::Mie->can('import'), 'The module loads with an import method' );

done_testing();

1;
