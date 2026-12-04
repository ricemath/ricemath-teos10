function [out, err] = specvol_anom_standard(sa, ct, p)
% SPECVOL_ANOM_STANDARD TEOS-10 specvol_anom_standard.
%   out = ricemath.teos10.specvol_anom_standard(sa, ct, p)
% Inputs (real arrays):
%   sa: g/kg
%   ct: degrees C
%   p: dbar
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_teos10_call('specvol_anom_standard', nargout, sa, ct, p);
end
