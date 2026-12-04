function out = sigma3(sa, ct)
%SIGMA3 TEOS-10 function sigma3, through the C library.
%   out = ricemath.teos10.sigma3(sa, ct)
%
%   Inputs (real arrays; scalars broadcast; a single input gives single):
%       sa  Absolute Salinity, g/kg
%       ct  Conservative Temperature, degrees C
%
%   Outputs: 1 result array(s) with the input shape, in the units of the
%   Rust documentation of `sigma3`.
%
%   Errors: ricemath:teos10:<kind name> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_teos10_call('sigma3', sa, ct);
end
