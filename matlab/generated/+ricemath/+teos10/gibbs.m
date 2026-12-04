function out = gibbs(ns, nt, np, sa, t, p)
%GIBBS TEOS-10 function gibbs, through the C library.
%   out = ricemath.teos10.gibbs(ns, nt, np, sa, t, p)
%
%   Inputs (real arrays; scalars broadcast; a single input gives single):
%       ns  salinity derivative order, nonnegative integer
%       nt  temperature derivative order, nonnegative integer
%       np  pressure derivative order, nonnegative integer
%       sa  Absolute Salinity, g/kg
%       t  in-situ temperature, degrees C
%       p  sea pressure, dbar
%
%   Outputs: 1 result array(s) with the input shape, in the units of the
%   Rust documentation of `gibbs`.
%
%   Errors: ricemath:teos10:<kind name> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_teos10_call('gibbs', ns, nt, np, sa, t, p);
end
