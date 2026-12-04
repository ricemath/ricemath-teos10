function [out, err] = ct_from_enthalpy(sa, h, p)
% CT_FROM_ENTHALPY TEOS-10 ct_from_enthalpy.
%   out = ricemath.teos10.ct_from_enthalpy(sa, h, p)
% Inputs (real arrays):
%   sa: g/kg
%   h: J/kg
%   p: dbar
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_teos10_call('ct_from_enthalpy', nargout, sa, h, p);
end
