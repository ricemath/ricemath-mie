package main;

use strict;
use warnings;
use Test2::V0;
use Carp qw(croak);
use File::Spec;
use FindBin;

# The licence file of the distribution must carry the full text of both licences.
my $dist    = File::Spec->catdir( $FindBin::Bin, '..' );
my $licence = File::Spec->catfile( $dist, 'LICENSE' );

ok( -f $licence, 'LICENSE is a file of the distribution' );

open my $fh, '<', $licence or croak "Cannot read $licence: $!";
my @lines = <$fh>;
close $fh or croak "Cannot close $licence: $!";
chomp @lines;

ok(
    ( grep { $_ eq 'TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION' } @lines ),
    'LICENSE has the Apache licence text'
);
ok(
    ( grep { /^Permission\ is\ hereby\ granted,\ free\ of\ charge/xms } @lines ),
    'LICENSE has the MIT licence text'
);

done_testing();

1;
