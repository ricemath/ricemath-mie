package Math::RiceMath::Mie;

use strict;
use warnings;
use Exporter qw(import);
use Math::RiceMath::Mie::Error;
use Math::RiceMath::Mie::FFI;

our $VERSION = '0.1.0';

# One row per function: name, C name, kind of result, argument names.
my @TABLE = (
    [ 'terms',                       'rm_mie_terms',                       'size',    'x' ],
    [ 'work_len',                    'rm_mie_work_len',                    'size',    'x' ],
    [ 'coefficients',                'rm_mie_coefficients',                'coef',    qw(x m a b) ],
    [ 'internal_coefficients',       'rm_mie_internal_coefficients',       'coef',    qw(x m a b) ],
    [ 'forward_amplitude',           'rm_mie_forward_amplitude',           'complex', qw(x m work) ],
    [ 'back_amplitude',              'rm_mie_back_amplitude',              'complex', qw(x m work) ],
    [ 'q_ext_optical_theorem',       'rm_mie_q_ext_optical_theorem',       'real',    qw(x m work) ],
    [ 'amplitude_s1',                'rm_mie_amplitude_s1',                'complex', qw(x m mu work) ],
    [ 'amplitude_s2',                'rm_mie_amplitude_s2',                'complex', qw(x m mu work) ],
    [ 'asymmetry',                   'rm_mie_asymmetry',                   'real',    qw(x m work) ],
    [ 'q_pr',                        'rm_mie_q_pr',                        'real',    qw(x m work) ],
    [ 'q_back',                      'rm_mie_q_back',                      'real',    qw(x m work) ],
    [ 'lidar_ratio',                 'rm_mie_lidar_ratio',                 'real',    qw(x m work) ],
    [ 'q_ext',                       'rm_mie_q_ext',                       'real',    qw(x m work) ],
    [ 'q_sca',                       'rm_mie_q_sca',                       'real',    qw(x m work) ],
    [ 'q_abs',                       'rm_mie_q_abs',                       'real',    qw(x m work) ],
    [ 'single_scattering_albedo',    'rm_mie_single_scattering_albedo',    'real',    qw(x m work) ],
    [ 'mean_q_ext',                  'rm_mie_mean_q_ext',                  'real',    qw(xs weights m work) ],
    [ 'mean_q_sca',                  'rm_mie_mean_q_sca',                  'real',    qw(xs weights m work) ],
    [ 'mean_q_abs',                  'rm_mie_mean_q_abs',                  'real',    qw(xs weights m work) ],
    [ 'anomalous_diffraction_q_ext', 'rm_mie_anomalous_diffraction_q_ext', 'real',    qw(x m) ],
    [ 'anomalous_diffraction_q_abs', 'rm_mie_anomalous_diffraction_q_abs', 'real',    qw(x m) ],
);

our @EXPORT_OK = map { ( $_->[0], $_->[0] . '_f32' ) } @TABLE;

for my $row (@TABLE) {
    my ( $name, $cname, $out, @names ) = @{$row};
    for my $f32 ( 0, 1 ) {
        my $suffix = $f32 ? '_f32' : q{};
        my $spec = { cname => $cname . $suffix, f32 => $f32, out => $out, names => \@names };
        no strict 'refs';    ## no critic (ProhibitNoStrict)
        *{ $name . $suffix } = sub {
            my %args;
            @args{@names} = @_;
            return Math::RiceMath::Mie::FFI::invoke( $spec, \%args );
        };
    }
}

1;

__END__

=head1 NAME

Math::RiceMath::Mie - Perl bindings for RiceMath Mie scattering

=head1 SYNOPSIS

    use Math::RiceMath::Mie qw(q_ext terms);
    my $q = q_ext( 1.5, [ 1.5, 0.25 ] );

=head1 DESCRIPTION

This distribution provides Perl bindings over the RiceMath Mie C library
using FFI::Platypus 2.x. Each function has an C<_f32> twin that computes in
single precision. The complex index C<m> is an array ref C<[re, im]>, a hash
ref C<{re, im}> or a real number. A complex result is a hash ref
C<{re, im}>. The optional C<work> is a count of work elements; the default is
C<work_len(x)>.

=head1 FUNCTIONS

=over 4

=item terms(x), terms_f32(x)

Number of terms of the series.

=item work_len(x), work_len_f32(x)

Number of work elements that the other functions need.

=item coefficients(x, m, a, b), coefficients_f32(x, m, a, b)

The external coefficients. Returns C<{count, a, b}>; C<a> and C<b> are lists
of C<{re, im}>. The optional C<a> and C<b> are the buffer lengths.

=item internal_coefficients(x, m, c, d), internal_coefficients_f32(x, m, c, d)

The internal coefficients, with the same result as C<coefficients>.

=item forward_amplitude(x, m, work), forward_amplitude_f32(x, m, work)

The forward amplitude.

=item back_amplitude(x, m, work), back_amplitude_f32(x, m, work)

The backward amplitude.

=item q_ext_optical_theorem(x, m, work), q_ext_optical_theorem_f32(x, m, work)

The extinction efficiency from the optical theorem.

=item amplitude_s1(x, m, mu, work), amplitude_s1_f32(x, m, mu, work)

The amplitude S1 at the cosine C<mu>.

=item amplitude_s2(x, m, mu, work), amplitude_s2_f32(x, m, mu, work)

The amplitude S2 at the cosine C<mu>.

=item asymmetry(x, m, work), asymmetry_f32(x, m, work)

The asymmetry parameter.

=item q_pr(x, m, work), q_pr_f32(x, m, work)

The radiation pressure efficiency.

=item q_back(x, m, work), q_back_f32(x, m, work)

The backscatter efficiency.

=item lidar_ratio(x, m, work), lidar_ratio_f32(x, m, work)

The lidar ratio.

=item q_ext(x, m, work), q_ext_f32(x, m, work)

The extinction efficiency.

=item q_sca(x, m, work), q_sca_f32(x, m, work)

The scattering efficiency.

=item q_abs(x, m, work), q_abs_f32(x, m, work)

The absorption efficiency.

=item single_scattering_albedo(x, m, work), single_scattering_albedo_f32(x, m, work)

The single scattering albedo.

=item mean_q_ext(xs, weights, m, work), mean_q_ext_f32(xs, weights, m, work)

The weighted mean extinction efficiency over the list C<xs>.

=item mean_q_sca(xs, weights, m, work), mean_q_sca_f32(xs, weights, m, work)

The weighted mean scattering efficiency.

=item mean_q_abs(xs, weights, m, work), mean_q_abs_f32(xs, weights, m, work)

The weighted mean absorption efficiency.

=item anomalous_diffraction_q_ext(x, m), anomalous_diffraction_q_ext_f32(x, m)

The extinction efficiency in the anomalous diffraction approximation.

=item anomalous_diffraction_q_abs(x, m), anomalous_diffraction_q_abs_f32(x, m)

The absorption efficiency in the anomalous diffraction approximation.

=back

=head1 ERRORS

A non-zero code of the C library dies with an object of a subclass of
L<Math::RiceMath::Mie::Error>: C<InvalidInput>, C<NoValue>, C<NullPointer>,
C<Panic> or C<UnknownError>. Its fields are those of the C error detail. A
missing library dies with C<Math::RiceMath::Mie::Error::LibraryNotFound>.

=head1 LICENSE

MIT OR Apache-2.0

Copyright Kevin J. Rice.

=cut
