function out = pressure_freezing_ct(sa, ct)
%PRESSURE_FREEZING_CT TEOS-10 function pressure_freezing_ct, through the C library.
%   out = ricemath.teos10.pressure_freezing_ct(sa, ct)
%
%   Inputs (real arrays; scalars broadcast; a single input gives single):
%       sa  Absolute Salinity, g/kg
%       ct  Conservative Temperature, degrees C
%
%   Outputs: 1 result array(s) with the input shape, in the units of the
%   Rust documentation of `pressure_freezing_ct`.
%
%   Errors: ricemath:teos10:<kind name> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    out = ricemath_teos10_call('pressure_freezing_ct', sa, ct);
end
