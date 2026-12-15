package Math::RiceMath::Mie;

use strict;
use warnings;
use Exporter qw(import);
use Math::RiceMath::Mie::Error;
use Math::RiceMath::Mie::FFI;

our $VERSION = 'v0.1.2';

# One row per function: name, C name, kind of result, argument names.
my @TABLE = (
    [ 'terms',                    'rm_mie_terms',                    'size',    'x' ],
    [ 'work_len',                 'rm_mie_work_len',                 'size',    'x' ],
    [ 'coefficients',             'rm_mie_coefficients',             'coef',    qw(x m a b) ],
    [ 'internal_coefficients',    'rm_mie_internal_coefficients',    'coef',    qw(x m c d) ],
    [ 'forward_amplitude',        'rm_mie_forward_amplitude',        'complex', qw(x m work) ],
    [ 'back_amplitude',           'rm_mie_back_amplitude',           'complex', qw(x m work) ],
    [ 'q_ext_optical_theorem',    'rm_mie_q_ext_optical_theorem',    'real',    qw(x m work) ],
    [ 'amplitude_s1',             'rm_mie_amplitude_s1',             'complex', qw(x m mu work) ],
    [ 'amplitude_s2',             'rm_mie_amplitude_s2',             'complex', qw(x m mu work) ],
    [ 'asymmetry',                'rm_mie_asymmetry',                'real',    qw(x m work) ],
    [ 'q_pr',                     'rm_mie_q_pr',                     'real',    qw(x m work) ],
    [ 'q_back',                   'rm_mie_q_back',                   'real',    qw(x m work) ],
    [ 'lidar_ratio',              'rm_mie_lidar_ratio',              'real',    qw(x m work) ],
    [ 'q_ext',                    'rm_mie_q_ext',                    'real',    qw(x m work) ],
    [ 'q_sca',                    'rm_mie_q_sca',                    'real',    qw(x m work) ],
    [ 'q_abs',                    'rm_mie_q_abs',                    'real',    qw(x m work) ],
    [ 'single_scattering_albedo', 'rm_mie_single_scattering_albedo', 'real',    qw(x m work) ],
    [ 'mean_q_ext',               'rm_mie_mean_q_ext', 'real', qw(xs weights m work) ],
    [ 'mean_q_sca',               'rm_mie_mean_q_sca', 'real', qw(xs weights m work) ],
    [ 'mean_q_abs',               'rm_mie_mean_q_abs', 'real', qw(xs weights m work) ],
    [ 'anomalous_diffraction_q_ext', 'rm_mie_anomalous_diffraction_q_ext', 'real', qw(x m) ],
    [ 'anomalous_diffraction_q_abs', 'rm_mie_anomalous_diffraction_q_abs', 'real', qw(x m) ],
    [ 'mueller_s11',                 'rm_mie_mueller_s11',              'real', qw(x m mu work) ],
    [ 'mueller_s12',                 'rm_mie_mueller_s12',              'real', qw(x m mu work) ],
    [ 'mueller_s33',                 'rm_mie_mueller_s33',              'real', qw(x m mu work) ],
    [ 'mueller_s34',                 'rm_mie_mueller_s34',              'real', qw(x m mu work) ],
    [ 'phase_function',              'rm_mie_phase_function',           'real', qw(x m mu work) ],
    [ 'linear_polarization',         'rm_mie_linear_polarization',      'real', qw(x m mu work) ],
    [ 'henyey_greenstein_phase',     'rm_mie_henyey_greenstein_phase',  'real', qw(g mu) ],
    [ 'henyey_greenstein_sample',    'rm_mie_henyey_greenstein_sample', 'real', qw(g u) ],
    [ 'rayleigh_phase',              'rm_mie_rayleigh_phase',           'real', qw(mu) ],
    [ 'rayleigh_phase_sample',       'rm_mie_rayleigh_phase_sample',    'real', qw(u) ],
    [ 'size_parameter', 'rm_mie_size_parameter', 'real',    qw(radius wavelength n_medium) ],
    [ 'relative_index', 'rm_mie_relative_index', 'complex', qw(m_particle n_medium) ],
    [ 'cross_section',  'rm_mie_cross_section',  'real',    qw(q radius) ],
    [   'radius_from_size_parameter', 'rm_mie_radius_from_size_parameter',
        'real',                       qw(x wavelength n_medium)
    ],
    [   'wavelength_from_size_parameter', 'rm_mie_wavelength_from_size_parameter',
        'real',                           qw(x radius n_medium)
    ],
    [   'efficiency_from_cross_section', 'rm_mie_efficiency_from_cross_section',
        'real',                          qw(c radius)
    ],
    [   'mass_extinction_coefficient', 'rm_mie_mass_extinction_coefficient',
        'real',                        qw(q_ext radius density)
    ],
    [ 'rayleigh_q_sca',              'rm_mie_rayleigh_q_sca',              'real', qw(x m) ],
    [ 'rayleigh_q_abs',              'rm_mie_rayleigh_q_abs',              'real', qw(x m) ],
    [ 'rayleigh_q_ext',              'rm_mie_rayleigh_q_ext',              'real', qw(x m) ],
    [ 'rayleigh_q_back',             'rm_mie_rayleigh_q_back',             'real', qw(x m) ],
    [ 'rayleigh_q_ext_second_order', 'rm_mie_rayleigh_q_ext_second_order', 'real', qw(x m) ],
);

our @EXPORT_OK = map { ( $_->[0], $_->[0] . '_f32' ) } @TABLE;

for my $row (@TABLE) {
    my ( $name, $cname, $out, @names ) = @{$row};
    for my $f32 ( 0, 1 ) {
        my $suffix = $f32 ? '_f32' : q{};
        my $spec   = { cname => $cname . $suffix, f32 => $f32, out => $out, names => \@names };
        no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install table-driven symbols.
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

The internal coefficients. Returns C<{count, c, d}>; the optional C<c> and
C<d> are the buffer lengths.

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

=item mueller_s11(x, m, mu, work), mueller_s11_f32(x, m, mu, work)

The Mueller element S11 at the cosine C<mu>.

=item mueller_s12(x, m, mu, work), mueller_s12_f32(x, m, mu, work)

The Mueller element S12.

=item mueller_s33(x, m, mu, work), mueller_s33_f32(x, m, mu, work)

The Mueller element S33.

=item mueller_s34(x, m, mu, work), mueller_s34_f32(x, m, mu, work)

The Mueller element S34.

=item phase_function(x, m, mu, work), phase_function_f32(x, m, mu, work)

The phase function; its integral over the sphere is 1.

=item linear_polarization(x, m, mu, work), linear_polarization_f32(x, m, mu, work)

The degree of linear polarization.

=item henyey_greenstein_phase(g, mu), henyey_greenstein_phase_f32(g, mu)

The Henyey-Greenstein phase function for the asymmetry C<g>.

=item henyey_greenstein_sample(g, u), henyey_greenstein_sample_f32(g, u)

A scattering cosine from the uniform number C<u>.

=item rayleigh_phase(mu), rayleigh_phase_f32(mu)

The Rayleigh phase function.

=item rayleigh_phase_sample(u), rayleigh_phase_sample_f32(u)

A Rayleigh scattering cosine from the uniform number C<u>.

=item size_parameter(radius, wavelength, n_medium), size_parameter_f32(radius, wavelength, n_medium)

The size parameter.

=item relative_index(m_particle, n_medium), relative_index_f32(m_particle, n_medium)

The relative index. Returns C<{re, im}>.

=item cross_section(q, radius), cross_section_f32(q, radius)

The cross section from an efficiency.

=item radius_from_size_parameter(x, wavelength, n_medium), radius_from_size_parameter_f32(x, wavelength, n_medium)

The radius from the size parameter.

=item wavelength_from_size_parameter(x, radius, n_medium), wavelength_from_size_parameter_f32(x, radius, n_medium)

The wavelength from the size parameter.

=item efficiency_from_cross_section(c, radius), efficiency_from_cross_section_f32(c, radius)

The efficiency from a cross section.

=item mass_extinction_coefficient(q_ext, radius, density), mass_extinction_coefficient_f32(q_ext, radius, density)

The mass extinction coefficient.

=item rayleigh_q_sca(x, m), rayleigh_q_sca_f32(x, m)

The Rayleigh scattering efficiency.

=item rayleigh_q_abs(x, m), rayleigh_q_abs_f32(x, m)

The Rayleigh absorption efficiency.

=item rayleigh_q_ext(x, m), rayleigh_q_ext_f32(x, m)

The Rayleigh extinction efficiency.

=item rayleigh_q_back(x, m), rayleigh_q_back_f32(x, m)

The Rayleigh backscatter efficiency.

=item rayleigh_q_ext_second_order(x, m), rayleigh_q_ext_second_order_f32(x, m)

The Rayleigh extinction efficiency with the second-order term.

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
