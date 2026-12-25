function test_docs()
    % TEST_DOCS  The example output and script in docs/matlab.md match matlab/examples/example.m.
    % Copyright (c) 2026 Kevin J. Rice
    disp('run this file through run_tests()');
end

%!function lines = docs_block(text, marker, fence)
%! start = strfind(text, marker);
%! assert(~isempty(start), 'marker not found');
%! rest = text(start(1) + numel(marker):end);
%! tok = regexp(rest, ['```' fence '\n(.*?)\n```'], 'tokens', 'once');
%! assert(~isempty(tok), 'block not found');
%! lines = strsplit(tok{1}, "\n");
%!endfunction

%!test
%! text = fileread('docs/matlab.md');
%! script = fileread('matlab/examples/example.m');
%! got = strsplit(strtrim(evalc("source('matlab/examples/example.m')")), "\n");
%! want = docs_block(text, '<!-- expected output of matlab/examples/example.m -->', 'text');
%! assert(numel(got), numel(want), 'output line count differs');
%! for k = 1:numel(want)
%!   assert(got{k}, want{k}, sprintf('docs/matlab.md output line %d differs', k));
%! end
%! shown = docs_block(text, '## Quick start', 'matlab');
%! assert(strjoin(shown, "\n"), strtrim(script));

%!test
%! text = fileread('docs/matlab.md');
%! names = ricemath_nbody_mex('functions');
%! for k = 1:numel(names)
%!   assert(~isempty(strfind(text, ['ricemath.nbody.' names{k} '('])), names{k});
%! end

%!test
%! % Given the page examples, when evaluated, then every printed result matches.
%! text = fileread('docs/matlab.md');
%! blocks = regexp(text, '```matlab\n([^`]*?)\n```\s*```text\n(.*?)\n```', 'tokens');
%! assert(numel(blocks) >= 45, 'quick starts and every function need examples');
%! for k = 1:numel(blocks)
%!   got = strtrim(evalc(blocks{k}{1}));
%!   assert(got, strtrim(blocks{k}{2}), sprintf('page example %d', k));
%! end
%! sections = regexp(text, '(?m)^### ', 'split');
%! assert(numel(sections), 54);
%! for k = 2:numel(sections)
%!   % The 45 first sections have the full pattern. The 8 later sections have the short pattern.
%!   labels = {'In plain words', 'Call', 'Inputs', 'Result', 'Errors'};
%!   if k <= 46
%!     labels = {'In plain words', 'Call', 'Inputs', 'Result', 'Errors', 'Example', 'Method'};
%!     assert(~isempty(strfind(sections{k}, '| Name | Type and size | Unit | Meaning | Limits |')));
%!     assert(~isempty(strfind(sections{k}, '```matlab')));
%!   end
%!   for label = labels
%!     assert(~isempty(strfind(sections{k}, ['**' label{1} ':**'])));
%!   end
%! end
