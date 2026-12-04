function out = sigma0(sa, ct)
%SIGMA0 TEOS-10 function sigma0, through the C library.
%   out = ricemath.teos10.sigma0(sa, ct)
%
%   Inputs (real arrays; scalars broadcast; a single input gives single):
%       sa  Absolute Salinity, g/kg
%       ct  Conservative Temperature, degrees C
%
%   Outputs: 1 result array(s) with the input shape, in the units of the
%   Rust documentation of `sigma0`.
%
%   Errors: ricemath:teos10:<kind name> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_teos10_call('sigma0', sa, ct);
end
