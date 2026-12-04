function out = rho_ice(t, p)
%RHO_ICE TEOS-10 function rho_ice, through the C library.
%   out = ricemath.teos10.rho_ice(t, p)
%
%   Inputs (real arrays; scalars broadcast; a single input gives single):
%       t  in-situ temperature, degrees C
%       p  sea pressure, dbar
%
%   Outputs: 1 result array(s) with the input shape, in the units of the
%   Rust documentation of `rho_ice`.
%
%   Errors: ricemath:teos10:<kind name> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_teos10_call('rho_ice', t, p);
end
