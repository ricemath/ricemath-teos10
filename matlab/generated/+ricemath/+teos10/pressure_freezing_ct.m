function [out, err] = pressure_freezing_ct(sa, ct)
% PRESSURE_FREEZING_CT TEOS-10 pressure_freezing_ct.
%   out = ricemath.teos10.pressure_freezing_ct(sa, ct)
% Inputs (real arrays):
%   sa: g/kg
%   ct: degrees C
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_teos10_call('pressure_freezing_ct', nargout, sa, ct);
end
