use lib "$ENV{HOME}/perl5/lib/perl5"; use lib "perl/lib";
use Math::RiceMath::Teos10 qw(frazil_ratios_adiabatic frazil_properties frazil_properties_potential);
printf "%.12e %.12e %.12e\n", @{ frazil_ratios_adiabatic(35, 10, 0.01) };
printf "%.12f %.12f %.12f\n", @{ frazil_properties(34.65, -10842.58911218056, 10) };
printf "%.12f %.12f %.12f\n", @{ frazil_properties_potential(34.65, -10939.975897121746, 10) };
