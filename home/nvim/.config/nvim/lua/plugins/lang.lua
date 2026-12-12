return {
  {
    "mrcjkb/rustaceanvim",
    version = "^9",
    lazy = false,
    init = function()
      vim.g.rustaceanvim = {
        dap = {
          configuration = { type = "rust_gdb", name = "Rust (gdb)", request = "launch", stopAtBeginningOfMainSubprogram = false },
        },
        server = {
          on_attach = function(_, buf)
            local function map(lhs, rhs, desc) vim.keymap.set("n", lhs, rhs, { buffer = buf, desc = desc }) end
            map("<leader>Rr", function() vim.cmd.RustLsp("runnables") end, "Run a target or test")
            map("<leader>Rd", function() vim.cmd.RustLsp("debuggables") end, "Debug a target or test")
            map("<leader>Rl", function() vim.cmd.RustLsp({ "runnables", bang = true }) end, "Run the last target again")
            map("<leader>Rt", function() vim.cmd.RustLsp("testables") end, "Pick a test")
            map("<leader>Rm", function() vim.cmd.RustLsp("expandMacro") end, "Expand the macro")
            map("<leader>Re", function() vim.cmd.RustLsp("explainError") end, "Explain this error")
            map("<leader>RD", function() vim.cmd.RustLsp("renderDiagnostic") end, "Full compiler message")
            map("<leader>Rc", function() vim.cmd.RustLsp("openCargo") end, "Open Cargo.toml")
            map("<leader>Rp", function() vim.cmd.RustLsp("parentModule") end, "Parent module")
            map("<leader>Rj", function() vim.cmd.RustLsp("joinLines") end, "Join lines")
            map("gra", function() vim.cmd.RustLsp("codeAction") end, "Code action")
            map("K", function() vim.cmd.RustLsp({ "hover", "actions" }) end, "Docs and actions")
          end,
          default_settings = {
            ["rust-analyzer"] = {
              check = { command = "clippy" },
              cargo = { allFeatures = true },
              procMacro = { enable = true },
            },
          },
        },
      }
    end,
  },

  {
    "saecki/crates.nvim",
    version = "^0.7",
    event = { "BufRead Cargo.toml" },
    opts = {
      lsp = { enabled = true, actions = true, completion = true, hover = true },
      completion = { crates = { enabled = true } },
    },
  },
}
