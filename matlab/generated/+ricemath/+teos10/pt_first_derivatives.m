function [dpt_dsa, dpt_dct, err] = pt_first_derivatives(sa, ct)
% PT_FIRST_DERIVATIVES TEOS-10 pt_first_derivatives.
%   [dpt_dsa, dpt_dct] = ricemath.teos10.pt_first_derivatives(sa, ct)
% Inputs (real arrays):
%   sa: g/kg
%   ct: degrees C
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [dpt_dsa, dpt_dct, err] = ricemath_teos10_call('pt_first_derivatives', nargout, sa, ct);
end
