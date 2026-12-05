-- Understanding code: syntax tree, completion, formatting.
return {
  {
    "nvim-treesitter/nvim-treesitter",
    branch = "main",
    lazy = false,
    build = ":TSUpdate",
    config = function()
      local ts = require("nvim-treesitter")
      ts.install({
        "bash",
        "c",
        "cpp",
        "css",
        "diff",
        "gitcommit",
        "html",
        "javascript",
        "json",
        "lua",
        "luadoc",
        "markdown",
        "markdown_inline",
        "python",
        "query",
        "regex",
        "rust",
        "toml",
        "typescript",
        "typst",
        "vim",
        "vimdoc",
        "yaml",
      })
      local available = {}
      for _, lang in ipairs(ts.get_available()) do
        available[lang] = true
      end
      vim.api.nvim_create_autocmd("FileType", {
        group = vim.api.nvim_create_augroup("rice_treesitter", { clear = true }),
        callback = function(ev)
          local lang = vim.treesitter.language.get_lang(ev.match)
          if not lang then return end
          if pcall(vim.treesitter.start, ev.buf, lang) then
            vim.bo[ev.buf].indentexpr = "v:lua.require'nvim-treesitter'.indentexpr()"
          elseif available[lang] then
            ts.install(lang)
          end
        end,
      })
    end,
  },

  {
    "nvim-treesitter/nvim-treesitter-textobjects",
    branch = "main",
    event = { "BufReadPost", "BufNewFile" },
    init = function() vim.g.no_plugin_maps = true end,
    config = function()
      require("nvim-treesitter-textobjects").setup({ move = { set_jumps = true } })
      local move = require("nvim-treesitter-textobjects.move")
      local swap = require("nvim-treesitter-textobjects.swap")
      for key, spec in pairs({ f = { "@function.outer", "function" }, c = { "@class.outer", "class" }, a = { "@parameter.inner", "argument" } }) do
        vim.keymap.set({ "n", "x", "o" }, "]" .. key, function() move.goto_next_start(spec[1], "textobjects") end, { desc = "Next " .. spec[2] })
        vim.keymap.set({ "n", "x", "o" }, "[" .. key, function() move.goto_previous_start(spec[1], "textobjects") end, { desc = "Previous " .. spec[2] })
      end
      vim.keymap.set("n", "<leader>cl", function() swap.swap_next("@parameter.inner") end, { desc = "Swap argument with the next" })
      vim.keymap.set("n", "<leader>ch", function() swap.swap_previous("@parameter.inner") end, { desc = "Swap argument with the previous" })
    end,
  },

  -- completion: Enter accepts, Tab / Shift+Tab walk the list and snippet fields,
  -- Ctrl+Space opens it by hand, Ctrl+E closes it
  {
    "saghen/blink.cmp",
    version = "1.*",
    event = { "InsertEnter", "CmdlineEnter" },
    dependencies = { "rafamadriz/friendly-snippets" },
    opts = {
      keymap = {
        preset = "enter",
        ["<Tab>"] = { "select_next", "snippet_forward", "fallback" },
        ["<S-Tab>"] = { "select_prev", "snippet_backward", "fallback" },
      },
      appearance = { nerd_font_variant = "mono" },
      completion = {
        list = { selection = { preselect = false, auto_insert = true } },
        documentation = { auto_show = true, auto_show_delay_ms = 250 },
        menu = { draw = { treesitter = { "lsp" } } },
      },
      signature = { enabled = true },
      sources = {
        default = { "lazydev", "lsp", "path", "snippets", "buffer" },
        providers = { lazydev = { name = "LazyDev", module = "lazydev.integrations.blink", score_offset = 100 } },
      },
      cmdline = { completion = { menu = { auto_show = true } } },
      fuzzy = { implementation = "prefer_rust_with_warning" },
    },
  },

  -- formatting: <Space>cf formats now; <Space>uf turns format-on-save on or off (off at start)
  {
    "stevearc/conform.nvim",
    event = "BufWritePre",
    cmd = "ConformInfo",
    keys = {
      {
        "<leader>cf",
        function() require("conform").format({ async = true, lsp_format = "fallback" }) end,
        mode = { "n", "x" },
        desc = "Format file / selection",
      },
    },
    opts = {
      formatters_by_ft = {
        lua = { "stylua" },
        python = { "ruff_organize_imports", "ruff_format" },
        rust = { "rustfmt" },
        c = { "clang-format" },
        cpp = { "clang-format" },
        sh = { "shfmt" },
        bash = { "shfmt" },
        typst = { "typstyle" },
      },
      format_on_save = function()
        if vim.g.autoformat then return { timeout_ms = 1500, lsp_format = "fallback" } end
      end,
    },
  },
}
