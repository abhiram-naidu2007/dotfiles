-- Neovim, kept small on purpose: fast to start, easy to read, and built to teach.
-- Map of this config and every key: ~/dotfiles/docs/nvim.md   (inside nvim: <Space>tk)
--   lua/config   options, keys, autocommands, plugin manager
--   lua/plugins  one file per job: ui, editor, coding, lsp, lang, tools
--   lua/rice     own code: run the file, search the whole disk, trick of the day, Typst preview
-- Colours: colors/rice.lua is written by ~/dotfiles/src/theme/apply.py (the desktop palette).
vim.loader.enable()
for _, p in ipairs({ "perl", "ruby", "node", "python3" }) do
  vim.g["loaded_" .. p .. "_provider"] = 0
end
vim.g.mapleader = " "
_G.dd = function(...) Snacks.debug.inspect(...) end
_G.bt = function() Snacks.debug.backtrace() end
vim.g.maplocalleader = "\\"

require("config.options")
require("config.lazy")
require("config.keymaps")
require("config.autocmds")
