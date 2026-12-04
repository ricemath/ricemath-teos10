function out = specvol(sa, ct, p)
%SPECVOL TEOS-10 function specvol, through the C library.
%   out = ricemath.teos10.specvol(sa, ct, p)
%
%   Inputs (real arrays; scalars broadcast; a single input gives single):
%       sa  Absolute Salinity, g/kg
%       ct  Conservative Temperature, degrees C
%       p  sea pressure, dbar
%
%   Outputs: 1 result array(s) with the input shape, in the units of the
%   Rust documentation of `specvol`.
%
%   Errors: ricemath:teos10:<kind name> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_teos10_call('specvol', sa, ct, p);
end
