function out = alpha(sa, ct, p)
%ALPHA TEOS-10 function alpha, through the C library.
%   out = ricemath.teos10.alpha(sa, ct, p)
%
%   Inputs (real arrays; scalars broadcast; a single input gives single):
%       sa  Absolute Salinity, g/kg
%       ct  Conservative Temperature, degrees C
%       p  sea pressure, dbar
%
%   Outputs: 1 result array(s) with the input shape, in the units of the
%   Rust documentation of `alpha`.
%
%   Errors: ricemath:teos10:<kind name> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_teos10_call('alpha', sa, ct, p);
end
