function out = gibbs_ice(nt, np, t, p)
%GIBBS_ICE TEOS-10 function gibbs_ice, through the C library.
%   out = ricemath.teos10.gibbs_ice(nt, np, t, p)
%
%   Inputs (real arrays; scalars broadcast; a single input gives single):
%       nt  temperature derivative order, nonnegative integer
%       np  pressure derivative order, nonnegative integer
%       t  in-situ temperature, degrees C
%       p  sea pressure, dbar
%
%   Outputs: 1 result array(s) with the input shape, in the units of the
%   Rust documentation of `gibbs_ice`.
%
%   Errors: ricemath:teos10:<kind name> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_teos10_call('gibbs_ice', nt, np, t, p);
end
