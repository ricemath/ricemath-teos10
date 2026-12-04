function [out, err] = pt_from_entropy(sa, entropy)
% PT_FROM_ENTROPY TEOS-10 pt_from_entropy.
%   out = ricemath.teos10.pt_from_entropy(sa, entropy)
% Inputs (real arrays):
%   sa: g/kg
%   entropy: J/(kg K)
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_teos10_call('pt_from_entropy', nargout, sa, entropy);
end
