package main;

use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::Mie qw(size_parameter relative_index rayleigh_q_ext q_ext size_parameter_f32);
use Math::RiceMath::Mie::FFI ();

# Given the FFI layer replaced by recorders, when plain and measured calls run, then the plain path
# never reaches the propagation and the measured path passes independent inputs and reports the outputs.
my ( @plain_calls, @prop_calls, $prop_reply );
{
    no warnings 'redefine';    ## no critic (TestingAndDebugging::ProhibitNoWarnings) -- Replace the native layer.
    *Math::RiceMath::Mie::FFI::invoke = sub {
        my ( $spec, $args ) = @_;
        push @plain_calls, $spec->{cname};
        return $spec->{out} eq 'complex' ? { re => 1.5, im => 0.25 } : 5.5;
    };
    *Math::RiceMath::Mie::FFI::propagate = sub {
        my ( $cname, $values, $sds, $outputs ) = @_;
        push @prop_calls, [ $cname, [ @{$values} ], [ @{$sds} ], $outputs ];
        return $prop_reply;
    };
}

sub reply {
    my (%r) = @_;
    return {
        value   => $r{value}   // [5.5],
        std_dev => $r{std_dev} // [0.5],
        note    => $r{note}    // [0],
        grad    => $r{grad}    // [ 3, 4, 5 ],
    };
}

# Scenario: Plain Perl calls remain unchanged.
@plain_calls = @prop_calls = ();
is( size_parameter( 0.5, 0.55, 1.33 ), 5.5,         'plain call returns a number' );
is( \@plain_calls, ['rm_mie_size_parameter'],       'plain call uses the plain export' );
is( \@prop_calls,  [],                              'plain call does not propagate' );
is( ref relative_index( [ 1.5, 0.25 ], 1 ), 'HASH', 'complex index in array form stays plain' );
is( relative_index( { re => 1.5, im => 0.25 }, 1 )->{re}, 1.5, 'hash form stays plain' );
is( \@prop_calls, [], 'complex forms without records stay plain' );

# Scenario: Perl results match the uncertainty reference (the core is checked in tests/uncertain_reference.rs).
@plain_calls = @prop_calls = ();
$prop_reply  = reply();
my $r = size_parameter( { value => 0.5, std_dev => 0.01 }, 0.55, 1.33 );
is( $r->{value},    5.5,         'value is the plain result' );
is( $r->{std_dev},  0.5,         'std_dev comes from the core' );
is( $r->{gradient}, [ 3, 4, 5 ], 'gradient has one entry per input' );
is( \@prop_calls,
    [ [ 'rm_mie_size_parameter_propagate', [ 0.5, 0.55, 1.33 ], [ 0.01, 0, 0 ], 1 ] ],
    'numbers are exact and records are independent'
);
my $exact = size_parameter( { value => 0.5, std_dev => 0 }, 0.55, 1.33 );
is( $prop_calls[-1][2], [ 0, 0, 0 ], 'an all-exact call sends zero deviations' );
size_parameter_f32( { value => 0.5, std_dev => 0.01 }, 0.55, 1.33 );
is( $plain_calls[-1], 'rm_mie_size_parameter_f32',
    'the f32 form takes its value from the f32 call' );

# A complex index counts as m_re and m_im.
$prop_reply
    = reply( value => [ 1, 2 ], std_dev => [ 0.1, 0.2 ], note => [ 0, 0 ], grad => [ 1 .. 6 ] );
my $ri = relative_index( [ { value => 1.5, std_dev => 0.01 }, 0.25 ], 1 );
is( $prop_calls[-1][1], [ 1.5, 0.25, 1 ], 'array form splits into real and imaginary inputs' );
is( [ $ri->{re}{std_dev}, $ri->{im}{std_dev} ], [ 0.1, 0.2 ], 'two outputs' );

# Scenario: Perl rejects invalid inputs.
for my $sd ( -1, 9**9**9, 'nan' ) {
    my $e = dies { size_parameter( { value => 0.5, std_dev => $sd }, 0.55, 1.33 ) };
    isa_ok( $e, ['Math::RiceMath::Mie::Error::BadStdDev'], "std_dev $sd" );
    is( $e->field, 'std_dev', 'the field names std_dev' );
}
my $missing = dies { size_parameter( { value => 0.5 }, 0.55, 1.33 ) };
is( $missing->field, 'std_dev', 'a missing std_dev is named' );
my $nominal = dies { size_parameter( { value => 'abc', std_dev => 1 }, 0.55, 1.33 ) };
isa_ok( $nominal, ['Math::RiceMath::Mie::Error::InvalidInput'], 'invalid value' );
my $obj = bless {}, 'Math::RiceMath::Uncertain';
my $uo  = dies { size_parameter( $obj, 0.55, 1.33 ) };
isa_ok( $uo, ['Math::RiceMath::Mie::Error::InvalidInput'], 'Uncertain object' );
like(
    $uo->reason,
    qr/correlations\swould\sbe\slost/xms,
    'the reason explains the correlation loss'
);
like( dies { q_ext( { value => 2, std_dev => 0.1 }, 1.5 ) },
    qr/not\ssupported/xms, 'out-of-scope function' );

# Scenario: Perl reports input limits.
$prop_reply = reply( note => [ 1 + 256 * 2 ] );
my @warn;
{
    local $SIG{__WARN__} = sub { push @warn, $_[0] };
    my $near = rayleigh_q_ext( { value => 0.5, std_dev => 0.01 }, 1.5 );
    is( $near->{value}, 5.5, 'near_limit keeps the full result' );
}
like( $warn[0], qr/near_limit:\ m_re/xms, 'carp names the input' );

# Scenario: Perl reports unavailable outputs.
$prop_reply = reply(
    value   => [ 1,   2 ],
    std_dev => [ 0.1, 0.2 ],
    note    => [ 0,   2 + 256 * 1 ],
    grad    => [ 1 .. 6 ]
);
my $part = relative_index( { value => 1.5, std_dev => 0.01 }, 1 );
is( $part->{im}, undef, 'the affected output is undef' );
like( $part->{unavailable}{im}, qr/unavailable/xms, 'its reason is in unavailable' );
is( $part->{re}{std_dev}, 0.1, 'the other output stays normal' );

# Scenario: Perl documentation and gate pass (the page text is checked by tools/check_pages.py).
my $page = do { local ( @ARGV, $/ ) = ('../docs/perl.md'); -f $ARGV[0] ? <> : q{} };
SKIP: {
    skip 'repository checkout required', 2 if $page eq q{};
    like( $page, qr/Measured\ inputs\ and\ uncertainty/xms, 'the page has the section' );
    ok( index( $page, 'Plain call' ) > index( $page, 'A plain call is unchanged' ),
        'plain call comes first' );
}

done_testing;

1;
