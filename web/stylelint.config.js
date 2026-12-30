export default {
  extends: ['@primer/stylelint-config'],
  ignoreDisables: true,
  // Made and checked by scripts/check.d/colours (D-090).
  ignoreFiles: ['src/ui/colours.css'],
  rules: {
    // Beyond Primer's own rules, which read no width, height or time: a length or a time is one of its tokens.
    'unit-disallowed-list': [
      ['px', 'rem', 'em', 'pt', 'pc', 'cm', 'mm', 'in', 's', 'ms'],
      { message: 'A value outside the design system’s tokens: use one of its size or motion variables.' },
    ],
    'comment-pattern': [/^$/, { message: 'No comment in a style (AGENTS.md rule 11, D-043).' }],
  },
  overrides: [
    {
      files: ['src/**/*.css', '!src/ui/**'],
      rules: {
        'at-rule-disallowed-list': [['import'], { message: 'The design system is imported in web/src/ui/ alone.' }],
      },
    },
  ],
}
