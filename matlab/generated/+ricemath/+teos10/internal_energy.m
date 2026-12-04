function [out, err] = internal_energy(sa, ct, p)
% INTERNAL_ENERGY TEOS-10 internal_energy.
%   out = ricemath.teos10.internal_energy(sa, ct, p)
% Inputs (real arrays):
%   sa: g/kg
%   ct: degrees C
%   p: dbar
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_teos10_call('internal_energy', nargout, sa, ct, p);
end
