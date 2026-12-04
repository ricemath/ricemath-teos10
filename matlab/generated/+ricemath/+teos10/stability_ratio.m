function out = stability_ratio(sa1, ct1, p1, sa2, ct2, p2)
%STABILITY_RATIO TEOS-10 function stability_ratio, through the C library.
%   out = ricemath.teos10.stability_ratio(sa1, ct1, p1, sa2, ct2, p2)
%
%   Inputs (real arrays; scalars broadcast; a single input gives single):
%       sa1  Absolute Salinity, g/kg
%       ct1  Conservative Temperature, degrees C
%       p1  sea pressure, dbar
%       sa2  Absolute Salinity, g/kg
%       ct2  Conservative Temperature, degrees C
%       p2  sea pressure, dbar
%
%   Outputs: 1 result array(s) with the input shape, in the units of the
%   Rust documentation of `stability_ratio`.
%
%   Errors: ricemath:teos10:<kind name> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_teos10_call('stability_ratio', sa1, ct1, p1, sa2, ct2, p2);
end
