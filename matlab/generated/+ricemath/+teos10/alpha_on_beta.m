function out = alpha_on_beta(sa, ct, p)
%ALPHA_ON_BETA TEOS-10 function alpha_on_beta, through the C library.
%   out = ricemath.teos10.alpha_on_beta(sa, ct, p)
%
%   Inputs (real arrays; scalars broadcast; a single input gives single):
%       sa  Absolute Salinity, g/kg
%       ct  Conservative Temperature, degrees C
%       p  sea pressure, dbar
%
%   Outputs: 1 result array(s) with the input shape, in the units of the
%   Rust documentation of `alpha_on_beta`.
%
%   Errors: ricemath:teos10:<kind name> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_teos10_call('alpha_on_beta', sa, ct, p);
end
