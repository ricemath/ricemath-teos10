function out = latentheat_melting(sa, p)
%LATENTHEAT_MELTING TEOS-10 function latentheat_melting, through the C library.
%   out = ricemath.teos10.latentheat_melting(sa, p)
%
%   Inputs (real arrays; scalars broadcast; a single input gives single):
%       sa  Absolute Salinity, g/kg
%       p  sea pressure, dbar
%
%   Outputs: 1 result array(s) with the input shape, in the units of the
%   Rust documentation of `latentheat_melting`.
%
%   Errors: ricemath:teos10:<kind name> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_teos10_call('latentheat_melting', sa, p);
end
