-- Moving and editing: text objects, surround, jumps, files as a buffer, git in the margin.
return {
  -- mini.nvim: small modules, one repository
  {
    "echasnovski/mini.nvim",
    event = "VeryLazy",
    config = function()
      -- text objects: f function, c class (syntax tree), a argument, q quote, b bracket ...
      --   daf = delete a function, cia = change an argument, yiq = yank inside quotes
      local ai = require("mini.ai")
      ai.setup({
        n_lines = 500,
        custom_textobjects = {
          f = ai.gen_spec.treesitter({ a = "@function.outer", i = "@function.inner" }),
          c = ai.gen_spec.treesitter({ a = "@class.outer", i = "@class.inner" }),
        },
      })
      -- surround with the classic keys: ysiw" add, cs"' change, ds" delete, S in visual
      require("mini.surround").setup({
        mappings = {
          add = "ys",
          delete = "ds",
          replace = "cs",
          find = "",
          find_left = "",
          highlight = "",
          update_n_lines = "",
          suffix_last = "",
          suffix_next = "",
        },
        search_method = "cover_or_next",
      })
      vim.keymap.del("x", "ys")
      vim.keymap.set("x", "S", [[:<C-u>lua MiniSurround.add('visual')<CR>]], { silent = true, desc = "Surround selection" })
      vim.keymap.set("n", "yss", "ys_", { remap = true, desc = "Surround line" })
      require("mini.pairs").setup() -- closes brackets and quotes
      -- Alt+h/j/k/l in normal mode belongs to vim-tmux-navigator (splits + tmux panes);
      -- keep mini.move for visual-mode selection shifting only.
      require("mini.move").setup({
        mappings = {
          line_left = "",
          line_right = "",
          line_down = "",
          line_up = "",
        },
      })
      require("mini.splitjoin").setup() -- gS: one line of arguments <-> one per line
      local hi = require("mini.hipatterns")
      hi.setup({
        highlighters = {
          fixme = { pattern = "%f[%w]()FIXME()%f[%W]", group = "MiniHipatternsFixme" },
          hack = { pattern = "%f[%w]()HACK()%f[%W]", group = "MiniHipatternsHack" },
          todo = { pattern = "%f[%w]()TODO()%f[%W]", group = "MiniHipatternsTodo" },
          note = { pattern = "%f[%w]()NOTE()%f[%W]", group = "MiniHipatternsNote" },
          hex_color = hi.gen_highlighter.hex_color(), -- #a2bcfe is shown in its own colour
        },
      })
    end,
  },

  -- flash: s + two characters jumps anywhere on screen; S selects by syntax node
  {
    "folke/flash.nvim",
    opts = {},
    keys = {
      { "s", function() require("flash").jump() end, mode = { "n", "x", "o" }, desc = "Jump to (flash)" },
      { "S", function() require("flash").treesitter() end, mode = { "n", "o" }, desc = "Select a syntax node (flash)" },
      { "r", function() require("flash").remote() end, mode = "o", desc = "Operate somewhere else, come back (flash)" },
    },
  },

  -- oil: a folder is a buffer. Rename = edit the name, delete = dd, then :w applies it.
  {
    "stevearc/oil.nvim",
    lazy = false,
    opts = { view_options = { show_hidden = true }, skip_confirm_for_simple_edits = true, keymaps = { ["q"] = "actions.close" } },
    keys = { { "-", "<cmd>Oil<cr>", desc = "Open the folder of this file" } },
  },

  -- git: changed lines in the margin, hunks as text objects
  {
    "lewis6991/gitsigns.nvim",
    event = { "BufReadPre", "BufNewFile" },
    opts = {
      on_attach = function(buf)
        local gs = require("gitsigns")
        local function map(mode, lhs, rhs, desc) vim.keymap.set(mode, lhs, rhs, { buffer = buf, desc = desc }) end
        map("n", "]h", function() gs.nav_hunk("next") end, "Next changed hunk")
        map("n", "[h", function() gs.nav_hunk("prev") end, "Previous changed hunk")
        map("n", "<leader>gh", gs.preview_hunk_inline, "Show what changed here")
        map({ "n", "x" }, "<leader>ga", ":Gitsigns stage_hunk<cr>", "Stage hunk")
        map({ "n", "x" }, "<leader>gr", ":Gitsigns reset_hunk<cr>", "Undo hunk")
        map("n", "<leader>gb", function() gs.blame_line({ full = true }) end, "Who wrote this line")
        map({ "o", "x" }, "ih", ":<C-u>Gitsigns select_hunk<cr>", "Changed hunk")
      end,
    },
  },

  {
    "sindrets/diffview.nvim",
    cmd = { "DiffviewOpen", "DiffviewFileHistory" },
    opts = { enhanced_diff_hl = true },
    keys = {
      { "<leader>gv", "<cmd>DiffviewOpen<cr>", desc = "Review all changes side by side" },
      { "<leader>gH", "<cmd>DiffviewFileHistory %<cr>", desc = "History of this file" },
      { "<leader>gq", "<cmd>DiffviewClose<cr>", desc = "Close the diff view" },
    },
  },

  { "lambdalisue/vim-suda", cmd = { "SudaWrite", "SudaRead" } },

  {
    "MagicDuck/grug-far.nvim",
    cmd = "GrugFar",
    opts = { headerMaxWidth = 80 },
    keys = {
      { "<leader>S", function() require("grug-far").open({ prefills = { search = vim.fn.expand("<cword>") } }) end, desc = "Search and replace in all files" },
      { "<leader>S", function() require("grug-far").with_visual_selection() end, mode = "x", desc = "Search and replace the selection in all files" },
    },
  },

  {
    "folke/trouble.nvim",
    cmd = "Trouble",
    opts = {},
    keys = {
      { "<leader>xx", "<cmd>Trouble diagnostics toggle<cr>", desc = "Problems in the project" },
      { "<leader>xX", "<cmd>Trouble diagnostics toggle filter.buf=0<cr>", desc = "Problems in this file" },
      { "<leader>xs", "<cmd>Trouble symbols toggle<cr>", desc = "Symbols outline" },
      { "<leader>xr", "<cmd>Trouble lsp toggle win.position=right<cr>", desc = "Definitions and references" },
      {
        "]q",
        function()
          if require("trouble").is_open() then
            require("trouble").next({ skip_groups = true, jump = true })
          else
            pcall(vim.cmd.cnext)
          end
        end,
        desc = "Next item in the list",
      },
      {
        "[q",
        function()
          if require("trouble").is_open() then
            require("trouble").prev({ skip_groups = true, jump = true })
          else
            pcall(vim.cmd.cprev)
          end
        end,
        desc = "Previous item in the list",
      },
    },
  },

  -- follow each file's own indentation (tabs or spaces, 2 or 4 or 8)
  { "NMAC427/guess-indent.nvim", event = "BufReadPre", opts = {} },

  -- sessions: <Space>qs brings back the windows and buffers of this folder
  {
    "folke/persistence.nvim",
    event = "BufReadPre",
    opts = {},
    keys = {
      { "<leader>qs", function() require("persistence").load() end, desc = "Restore the session of this folder" },
      { "<leader>ql", function() require("persistence").load({ last = true }) end, desc = "Restore the last session" },
      { "<leader>qd", function() require("persistence").stop() end, desc = "Do not save this session" },
    },
  },

  {
    "christoomey/vim-tmux-navigator",
    init = function() vim.g.tmux_navigator_no_mappings = 1 end,
    cmd = { "TmuxNavigateLeft", "TmuxNavigateDown", "TmuxNavigateUp", "TmuxNavigateRight", "TmuxNavigatePrevious" },
    keys = {
      { "<M-h>", "<cmd>TmuxNavigateLeft<cr>", desc = "Split or tmux pane left" },
      { "<M-j>", "<cmd>TmuxNavigateDown<cr>", desc = "Split or tmux pane below" },
      { "<M-k>", "<cmd>TmuxNavigateUp<cr>", desc = "Split or tmux pane above" },
      { "<M-l>", "<cmd>TmuxNavigateRight<cr>", desc = "Split or tmux pane right" },
    },
  },
}
