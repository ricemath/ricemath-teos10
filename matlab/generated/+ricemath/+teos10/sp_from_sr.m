function [out, err] = sp_from_sr(sr)
% SP_FROM_SR TEOS-10 sp_from_sr.
%   out = ricemath.teos10.sp_from_sr(sr)
% Inputs (real arrays):
%   sr: g/kg
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_teos10_call('sp_from_sr', nargout, sr);
end
