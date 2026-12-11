local function dap(fn, ...)
  local args = { ... }
  return function() require("dap")[fn](unpack(args)) end
end

local function build_this_file()
  local file = vim.api.nvim_buf_get_name(0)
  local compiler = vim.bo.filetype == "cpp" and { "g++", "-std=c++20" } or { "gcc" }
  -- in your own cache, not /tmp: a fixed name there can be planted by another user
  local out = vim.fn.stdpath("cache") .. "/nvim-debug"
  vim.cmd("silent update")
  local cmd = vim.list_extend(compiler, { "-g", "-O0", "-Wall", "-Wextra", file, "-o", out, "-lm" })
  local result = vim.system(cmd, { text = true }):wait()
  if result.code ~= 0 then
    vim.notify(result.stderr, vim.log.levels.ERROR, { title = "Build failed" })
    return require("dap").ABORT
  end
  return out
end

return {
  {
    "mfussenegger/nvim-dap",
    dependencies = {
      { "rcarriga/nvim-dap-ui", dependencies = { "nvim-neotest/nvim-nio" } },
      "mfussenegger/nvim-dap-python",
      { "theHamsta/nvim-dap-virtual-text", opts = { highlight_changed_variables = true, show_stop_reason = true } },
    },
    keys = {
      { "<leader>db", dap("toggle_breakpoint"), desc = "Breakpoint on this line" },
      { "<leader>dB", function() require("dap").set_breakpoint(vim.fn.input("Stop when: ")) end, desc = "Breakpoint with a condition" },
      { "<leader>dc", dap("continue"), desc = "Start / continue" },
      { "<leader>do", dap("step_over"), desc = "Step over" },
      { "<leader>di", dap("step_into"), desc = "Step into" },
      { "<leader>dO", dap("step_out"), desc = "Step out" },
      { "<leader>dC", dap("run_to_cursor"), desc = "Run to the cursor" },
      { "<leader>dl", dap("run_last"), desc = "Run the last session again" },
      { "<leader>dt", dap("terminate"), desc = "Stop" },
      { "<leader>du", function() require("dapui").toggle() end, desc = "Debugger windows" },
      { "<leader>de", function() require("dapui").eval() end, mode = { "n", "x" }, desc = "Evaluate under cursor / selection" },
      { "<F5>", dap("continue"), desc = "Start / continue" },
      { "<S-F5>", dap("terminate"), desc = "Stop" },
      { "<F17>", dap("terminate"), desc = "which_key_ignore" },
      { "<F9>", dap("toggle_breakpoint"), desc = "Breakpoint on this line" },
      { "<F10>", dap("step_over"), desc = "Step over" },
      { "<F11>", dap("step_into"), desc = "Step into" },
      { "<S-F11>", dap("step_out"), desc = "Step out" },
      { "<F23>", dap("step_out"), desc = "which_key_ignore" },
    },
    config = function()
      local d, ui = require("dap"), require("dapui")
      ui.setup()
      d.listeners.after.event_initialized.rice = function() ui.open() end
      d.listeners.before.event_terminated.rice = function() ui.close() end
      d.listeners.before.event_exited.rice = function() ui.close() end

      local debugpy = vim.fn.stdpath("data") .. "/debugpy/bin/python"
      require("dap-python").setup(vim.uv.fs_stat(debugpy) and debugpy or "python3")

      d.adapters.gdb = {
        type = "executable",
        command = "gdb",
        args = { "--interpreter=dap", "--eval-command", "set print pretty on" },
      }
      d.adapters.rust_gdb = {
        type = "executable",
        command = "rust-gdb",
        args = { "--interpreter=dap", "--eval-command", "set print pretty on" },
        enrich_config = function(config, on_config)
          local env = {}
          for k, v in pairs(config.env or {}) do
            if type(k) == "number" then
              local key, value = tostring(v):match("^([^=]+)=(.*)$")
              if key then env[key] = value end
            else
              env[k] = type(v) == "table" and table.concat(v, ":") or tostring(v)
            end
          end
          config = vim.deepcopy(config)
          config.env = next(env) and env or nil
          on_config(config)
        end,
      }
      local gdb_configs = {
        {
          type = "gdb",
          request = "launch",
          name = "Build and debug this file",
          program = build_this_file,
          cwd = "${workspaceFolder}",
          stopAtBeginningOfMainSubprogram = false,
        },
        {
          type = "gdb",
          request = "launch",
          name = "Debug a program",
          program = function() return require("dap.utils").pick_file({ executables = true }) end,
          cwd = "${workspaceFolder}",
          stopAtBeginningOfMainSubprogram = false,
        },
        {
          type = "gdb",
          request = "attach",
          name = "Attach to a running program",
          pid = function() return require("dap.utils").pick_process() end,
          cwd = "${workspaceFolder}",
        },
      }
      d.configurations.c = gdb_configs
      d.configurations.cpp = gdb_configs

      vim.fn.sign_define("DapBreakpoint", { text = "●", texthl = "DiagnosticError" })
      vim.fn.sign_define("DapBreakpointCondition", { text = "◆", texthl = "DiagnosticError" })
      vim.fn.sign_define("DapStopped", { text = "▶", texthl = "DiagnosticWarn", linehl = "CursorLine" })
    end,
  },

  {
    "nvim-neotest/neotest",
    dependencies = { "nvim-neotest/nvim-nio", "nvim-lua/plenary.nvim", "nvim-neotest/neotest-python" },
    keys = {
      { "<leader>Tt", function() require("neotest").run.run() end, desc = "Run the nearest test" },
      { "<leader>Tf", function() require("neotest").run.run(vim.fn.expand("%")) end, desc = "Run the tests of this file" },
      { "<leader>Ta", function() require("neotest").run.run(vim.uv.cwd()) end, desc = "Run all tests" },
      { "<leader>Tl", function() require("neotest").run.run_last() end, desc = "Run the last test again" },
      { "<leader>Td", function() require("neotest").run.run({ strategy = "dap" }) end, desc = "Debug the nearest test" },
      { "<leader>Ts", function() require("neotest").summary.toggle() end, desc = "Test tree" },
      { "<leader>To", function() require("neotest").output.open({ enter = true, auto_close = true }) end, desc = "Output of this test" },
      { "<leader>TO", function() require("neotest").output_panel.toggle() end, desc = "Output panel" },
      { "<leader>Tx", function() require("neotest").run.stop() end, desc = "Stop the tests" },
      { "]t", function() require("neotest").jump.next({ status = "failed" }) end, desc = "Next failed test" },
      { "[t", function() require("neotest").jump.prev({ status = "failed" }) end, desc = "Previous failed test" },
    },
    config = function()
      require("neotest").setup({
        adapters = {
          require("neotest-python")({ runner = "pytest", dap = { justMyCode = false } }),
          require("rustaceanvim.neotest"),
        },
      })
    end,
  },
}
