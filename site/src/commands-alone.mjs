// What a terminal's Copy button gives: its commands alone, with no prompt and nothing they print.
export const commandsAlone = () => ({
  name: 'commands-alone',
  hooks: {
    postprocessRenderedBlock: ({ codeBlock, renderData }) => {
      if (codeBlock.language !== 'console') return
      const commands = codeBlock.code.split('\n').filter((line) => line.startsWith('$ ')).map((line) => line.slice(2))
      const visit = (node) => {
        if (node.properties?.dataCode !== undefined) node.properties.dataCode = commands.join('\u007f')
        node.children?.forEach(visit)
      }
      visit(renderData.blockAst)
    },
  },
})
