package Math::RiceMath::Mie::Uncertain;

use strict;
use warnings;
use Carp         ();
use Scalar::Util qw(blessed looks_like_number);
use Math::RiceMath::Mie::Error;

our $VERSION = 'v0.1.2';

my $ERROR = 'Math::RiceMath::Mie::Error';
my $INF   = 9**9**9;

# Functions with a C propagation export: the number of outputs.
my %OUTPUTS = (
    (   map { $_ => 1 }
            qw(
            anomalous_diffraction_q_ext anomalous_diffraction_q_abs rayleigh_phase
            henyey_greenstein_phase henyey_greenstein_sample rayleigh_phase_sample
            size_parameter cross_section radius_from_size_parameter
            wavelength_from_size_parameter efficiency_from_cross_section
            mass_extinction_coefficient rayleigh_q_sca rayleigh_q_abs rayleigh_q_ext
            rayleigh_q_back rayleigh_q_ext_second_order )
    ),
    relative_index => 2,
);

sub _fail {
    my ( $class, $field, $reason ) = @_;
    return "${ERROR}::${class}"->throw(
        kind_name => $class eq 'BadStdDev' ? 'bad_std_dev' : 'invalid_input',
        field     => $field,
        reason    => $reason,
    );
}

sub _is_uncertain {
    my ($v) = @_;
    return blessed($v) && ref($v) =~ /Uncertain/xms;
}

sub _is_record {
    my ($v) = @_;
    return ref $v eq 'HASH' && ( exists $v->{value} || exists $v->{std_dev} );
}

# True when a value is a record, or a complex container that holds one.
sub _holds_record {
    my ($v) = @_;
    return 1 if _is_record($v) || _is_uncertain($v);
    return 0 if blessed $v;
    my @parts = ref $v eq 'ARRAY' ? @{$v} : ref $v eq 'HASH' ? @{$v}{qw(re im)} : ();
    return scalar grep { defined && ( _is_record($_) || _is_uncertain($_) ) } @parts;
}

# Split one scalar into ( nominal, std_dev ); a plain number is exact.
sub _scalar {
    my ( $v, $name ) = @_;
    _fail( 'InvalidInput', $name,
              'a RiceMath Uncertain object is not accepted because its correlations would be lost; '
            . 'pass { value => ..., std_dev => ... } records and apply your correlation matrix to the gradient'
    ) if _is_uncertain($v);
    return ( $v, 0 ) if !ref $v;
    _fail( 'InvalidInput', $name, 'must be a number or a { value, std_dev } record' )
        if !_is_record($v);
    _fail( 'InvalidInput', $name, 'value must be a finite number' )
        if !defined $v->{value} || ref $v->{value} || !looks_like_number( $v->{value} );
    my $sd = $v->{std_dev};
    _fail( 'BadStdDev', 'std_dev', "std_dev of $name is missing, negative, infinite or NaN" )
        if !defined $sd
        || ref $sd
        || !looks_like_number($sd)
        || $sd != $sd
        || $sd < 0
        || $sd == $INF;
    return ( $v->{value} + 0, $sd + 0 );
}

sub _split {
    my ( $v, $name ) = @_;
    my ( $re, $im )
        = ref $v eq 'ARRAY'                   ? @{$v}
        : ref $v eq 'HASH' && !_is_record($v) ? @{$v}{qw(re im)}
        :                                       ( $v, 0 );
    my ( $nr, $sr ) = _scalar( $re // 0, "$name.re" );
    my ( $ni, $si ) = _scalar( $im // 0, "$name.im" );
    return ( [ $nr, $ni ], [ $sr, $si ] );
}

sub _label {
    my ( $names, $note ) = @_;
    my $pos = $note >> 8;
    return $pos > 0 && $pos <= @{$names} ? $names->[ $pos - 1 ] : 'an input';
}

# Run a call with measured arguments. Returns the result in a list, or an empty list for a plain call.
sub run {
    my ( $spec, $fname, $args ) = @_;
    my $base = $fname;
    $base =~ s/_f32$//xms;
    my @arg_names = @{ $spec->{names} };
    return if !grep { _holds_record($_) } @{$args};
    Carp::croak("$fname: measured inputs are not supported for this function")
        if !$OUTPUTS{$base};
    Carp::croak("$fname: too many arguments") if @{$args} > @arg_names;

    my ( @nominal, @values, @sds, @names );
    for my $i ( 0 .. $#{$args} ) {
        my $name = $arg_names[$i];
        if ( $name eq 'm' || $name eq 'm_particle' ) {
            my ( $n, $s ) = _split( $args->[$i], $name );
            push @nominal, $n;
            push @values,  @{$n};
            push @sds,     @{$s};
            push @names,   'm_re', 'm_im';
        }
        else {
            my ( $n, $s ) = _scalar( $args->[$i], $name );
            push @nominal, $n;
            push @values,  $n;
            push @sds,     $s;
            push @names,   $name;
        }
    }

    # The plain call on the nominal values: its errors name the invalid nominal input.
    my $plain = Math::RiceMath::Mie->can($fname)->(@nominal);
    my $outs  = $OUTPUTS{$base};
    my $r
        = Math::RiceMath::Mie::FFI::propagate( "rm_mie_${base}_propagate", \@values, \@sds, $outs );
    my $n_in   = @values;
    my @labels = $outs == 2 ? qw(re im) : ('value');
    my ( @rows, %unavailable );
    for my $k ( 0 .. $outs - 1 ) {
        my $note = $r->{note}[$k];
        my @grad = @{ $r->{grad} }[ $k * $n_in .. $k * $n_in + $n_in - 1 ];
        my $bad  = ( $note & 255 ) == 2 || grep { $_ != $_ || abs($_) == $INF } @grad;
        if ($bad) {
            $unavailable{ $labels[$k] } = 'unavailable: ' . _label( \@names, $note );
            push @rows, undef;
            next;
        }
        Carp::carp( 'near_limit: ' . _label( \@names, $note ) ) if ( $note & 255 ) == 1;
        my $nominal = $outs == 2 ? $plain->{ $labels[$k] } : $plain;
        push @rows, { value => $nominal, std_dev => $r->{std_dev}[$k], gradient => \@grad };
    }
    my $out
        = $outs == 2       ? { re => $rows[0], im => $rows[1] }
        : defined $rows[0] ? { %{ $rows[0] } }
        :                    { value => undef, std_dev => undef, gradient => undef };
    $out->{unavailable} = \%unavailable;
    return ($out);
}

1;

__END__

=head1 NAME

Math::RiceMath::Mie::Uncertain - internal measured-input path of Math::RiceMath::Mie

=head1 DESCRIPTION

Internal. Reached only after a call has an argument that is not a plain number. A record
C<< { value => ..., std_dev => ... } >> is an independent measured input; a plain number is exact.
Use L<Math::RiceMath::Mie> instead.

=cut
