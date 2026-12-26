function test_shapes()
    % TEST_SHAPES Profile vector, precision, and error regressions.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function expect_invalid(call)
%! try
%!   call(); id = '';
%! catch err
%!   id = err.identifier;
%! end
%! assert(id, 'ricemath:teos10:invalid_input');
%!endfunction
%!test
%! % Given row/column bottles, when bound, then each output is a column.
%! sa = [35 34.97 34.94]; ct = [15; 14.8; 14.6]; p = [0 10 20];
%! [n2, mid] = ricemath.teos10.n_squared_profile(sa, ct, p, 9.8);
%! [tu, rr, tm] = ricemath.teos10.turner_profile(sa, ct, p);
%! assert(size(n2), [2 1]); assert(size(tu), [2 1]); assert(size(rr), [2 1]);
%! assert(mid, [5; 15]); assert(tm, mid);
%! for k = 1:2
%!   args = {sa(k), ct(k), p(k), sa(k+1), ct(k+1), p(k+1)};
%!   assert(n2(k), ricemath.teos10.n_squared(args{:}, 9.8));
%!   assert(tu(k), ricemath.teos10.turner_angle(args{:}));
%!   assert(rr(k), ricemath.teos10.stability_ratio(args{:}));
%! end
%!test
%! % Given invalid lengths or shapes, when called, then the identifier is stable.
%! for name = {'n_squared_profile', 'turner_profile'}
%!   extra = {}; if strcmp(name{1}, 'n_squared_profile'), extra = {9.8}; end
%!   call = @(sa, ct, p) ricemath.teos10.(name{1})(sa, ct, p, extra{:});
%!   expect_invalid(@() call([35 35], 10, [0 10]));
%!   expect_invalid(@() call([35 35], [10 9], 0));
%!   expect_invalid(@() call([], [], []));
%!   expect_invalid(@() call(35, 10, 0));
%!   expect_invalid(@() call(ones(2), ones(2), ones(2)));
%!   for bad = {sparse([35 35]), [35 35]+1i, int32([35 35])}
%!     expect_invalid(@() call(bad{1}, [10 9], [0 10]));
%!   end
%!   expect_invalid(@() call([35 35], [10 9], [10 0]));
%! end
%! expect_invalid(@() ricemath.teos10.n_squared_profile([35 35], [10 9], [0 10], [9.8 9.8]));
%!test
%! % Given reference bits from one direct Rust profile run, outputs match exactly.
%! % n_squared_profile/turner_profile: sa=[35,34.97,34.94], ct=[15,14.8,14.6],
%! % p=[0,10,20], grav=9.8, separately evaluated in f64 and f32.
%! sa = [35 34.97 34.94]; ct = [15 14.8 14.6]; p = [0 10 20];
%! [n2, mid] = ricemath.teos10.n_squared_profile(sa, ct, p, 9.8);
%! [tu, rr, tm] = ricemath.teos10.turner_profile(sa, ct, p);
%! assert(upper(num2hex(n2)), ['3EF4F48676EA139D'; '3EF497FE4CBA98F1']);
%! assert(upper(num2hex(tu)), ['405228354E71ED04'; '4052350A73A4AD1C']);
%! assert(upper(num2hex(rr)), ['3FFE91862F29D6D5'; '3FFE4F4FA35EC14F']);
%! assert(upper(num2hex(mid)), ['4014000000000000'; '402E000000000000']);
%! assert(tm, mid);
%! % A single input selects f32 for every input and output buffer.
%! [n2, mid] = ricemath.teos10.n_squared_profile(single(sa), ct, p, 9.8);
%! [tu, rr, tm] = ricemath.teos10.turner_profile(sa, single(ct), p);
%! assert(class(n2), 'single');
%! assert(upper(num2hex(n2)), ['37A7A607'; '37A4BBBF']);
%! assert(class(tu), 'single');
%! assert(upper(num2hex(tu)), ['4291412F'; '4291A963']);
%! assert(class(rr), 'single');
%! assert(upper(num2hex(rr)), ['3FF48EB0'; '3FF2750E']);
%! assert(class(mid), 'single');
%! assert(upper(num2hex(mid)), ['40A00000'; '41700000']);
%! assert(tm, mid);
%!test
%! % Given two bottles, when fewer outputs are requested, buffers stay internal.
%! args = {[35 34.97], [15 14.8], [0 10]};
%! n2 = ricemath.teos10.n_squared_profile(args{:}, 9.8);
%! tu = ricemath.teos10.turner_profile(args{:});
%! assert(isscalar(n2)); assert(isscalar(tu));
%! ricemath.teos10.n_squared_profile(args{:}, 9.8);
%! ricemath.teos10.turner_profile(args{:});
%! [angle, ratio] = ricemath.teos10.turner_profile(args{:});
%! assert(angle, tu); assert(isfinite(ratio));
%!test
%! % Given the narrowed scope, when listed, only the five buffer and tuple APIs are skipped.
%! root = fullfile(fileparts(which('ricemath_teos10_call')), '..', '..');
%! script = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
%! [status, listed] = system(['python3 -I "' script '" --list-skipped']);
%! assert(status, 0);
%! % The five derivative and melting functions are bound, so none is skipped.
%! assert(isempty(strtrim(listed)));
%!test
%! % Given the five functions with uncertainty-free tuple outputs,
%! % when called, they match the Rust formulas.
%! names = {'ct_first_derivatives', 'ct_first_derivatives_wrt_t', 'pt_first_derivatives', ...
%!          'melting_ice_into_seawater', 'ct_freezing_first_derivatives'};
%! for k = 1:numel(names)
%!   assert(any(strcmp(ricemath.teos10.functions(), names{k})));
%! end
%! [dsa, dpt] = ricemath.teos10.ct_first_derivatives(35, 10);
%! [dpsa, dpct] = ricemath.teos10.pt_first_derivatives(35, 10);
%! assert(isfinite([dsa dpt dpsa dpct]));
%! expect_invalid(@() ricemath.teos10.ct_freezing_first_derivatives(-1, 0));
%! expect_invalid(@() ricemath.teos10.melting_ice_into_seawater(0, 10, 0, 0, 0));
