package Locale::Maketext::Simple;
use strict;
use warnings;

use base 'Exporter';
our @EXPORT = qw(loc);

our $VERSION = '0.21';

sub import {
    my $class = shift;
    $class->export_to_level(1, $class, 'loc');
}

sub loc {
    my $format = shift;
    my $i = 1;
    for my $arg (@_) {
        $format =~ s/\[_$i\]/$arg/g;
        $i++;
    }
    return $format;
}

1;
