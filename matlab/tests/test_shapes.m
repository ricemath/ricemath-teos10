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
