function [out, err] = latentheat_melting(sa, p)
% LATENTHEAT_MELTING TEOS-10 latentheat_melting.
%   out = ricemath.teos10.latentheat_melting(sa, p)
% Inputs (real arrays):
%   sa: g/kg
%   p: dbar
% Output: array with input shape; scalars broadcast; single input gives single.
% Errors: ricemath:teos10:<kind name>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_teos10_call('latentheat_melting', nargout, sa, p);
end
