function [out, err] = stability_ratio(sa1, ct1, p1, sa2, ct2, p2)
% STABILITY_RATIO TEOS-10 stability_ratio.
%   out = ricemath.teos10.stability_ratio(sa1, ct1, p1, sa2, ct2, p2)
% Inputs (real arrays):
%   sa1: g/kg
%   ct1: degrees C
%   p1: dbar
%   sa2: g/kg
%   ct2: degrees C
%   p2: dbar
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_teos10_call('stability_ratio', nargout, sa1, ct1, p1, sa2, ct2, p2);
end
