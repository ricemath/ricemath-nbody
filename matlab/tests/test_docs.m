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
%! shown = docs_block(text, '## Example', 'matlab');
%! assert(strjoin(shown, "\n"), strtrim(script));

%!test
%! text = fileread('docs/matlab.md');
%! names = ricemath_nbody_mex('functions');
%! for k = 1:numel(names)
%!   assert(~isempty(strfind(text, ['ricemath.nbody.' names{k} '('])), names{k});
%! end

%!test
%! % Given every example block of docs/matlab.md, when it runs, then its output equals the text block after it.
%! text = fileread('docs/matlab.md');
%! blocks = regexp(text, '<!-- example: (\w+) -->\n```matlab\n(.*?)\n```\n\n```text\n(.*?)\n```', 'tokens');
%! assert(numel(blocks) >= 40);
%! for k = 1:numel(blocks)
%!   got = strtrim(evalc(blocks{k}{2}));
%!   assert(got, strtrim(blocks{k}{3}), sprintf('example %s differs', blocks{k}{1}));
%! end

%!test
%! % Given the public functions, when the page is read, then each has its own section and an example block.
%! text = fileread('docs/matlab.md');
%! names = ricemath_nbody_mex('functions');
%! for k = 1:numel(names)
%!   assert(~isempty(strfind(text, ['### `' names{k} '`'])), names{k});
%!   assert(~isempty(strfind(text, ['<!-- example: ' names{k} ' -->'])), names{k});
%! end
