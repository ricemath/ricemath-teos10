function [out, err] = dynamic_enthalpy(sa, ct, p)
% DYNAMIC_ENTHALPY TEOS-10 dynamic_enthalpy.
%   out = ricemath.teos10.dynamic_enthalpy(sa, ct, p)
% Inputs (real arrays):
%   sa: g/kg
%   ct: degrees C
%   p: dbar
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_teos10_call('dynamic_enthalpy', nargout, sa, ct, p);
end
