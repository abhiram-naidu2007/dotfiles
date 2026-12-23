-- <Space>r: save and run the current file in a terminal below.
-- If input.txt sits next to the file, it is fed to the program (handy for contest problems).
local M = {}

local function root_with(name, from)
  local found = vim.fs.find(name, { upward = true, path = from })[1]
  return found and vim.fs.dirname(found)
end

local function run_bin() return vim.fn.shellescape(vim.fn.stdpath("cache") .. "/nvim-run") end

-- C++ files with `import std;` need the standard library built as a module. It is built once
-- into ~/.cache/nvim/cpp-std-<g++ build> (a g++ update gets a new folder) and reused after that.
local function cpp_with_std_module()
  local gxx = vim.uv.fs_stat(vim.fn.exepath("g++"))
  local cache = vim.fn.stdpath("cache") .. "/cpp-std-" .. (gxx and gxx.mtime.sec or 0)
  vim.fn.mkdir(cache, "p")
  local gpp = "g++ -std=c++23 -fmodules -O2 "
  local build = vim.uv.fs_stat(cache .. "/std.o") and "" or (gpp .. "-fsearch-include-path -c bits/std.cc && ")
  local out = run_bin()
  return "(cd " .. vim.fn.shellescape(cache) .. " && " .. build .. gpp .. "-Wall -Wextra %s std.o -o " .. out .. ") && " .. out
end

-- file type -> shell command (%s = quoted file path)
local runners = {
  python = function(file, dir)
    local venv = root_with(".venv", dir)
    return (venv and vim.fn.shellescape(venv .. "/.venv/bin/python") or "python3") .. " %s"
  end,
  lua = function() return "nvim -l %s" end,
  sh = function() return "bash %s" end,
  bash = function() return "bash %s" end,
  javascript = function() return "node %s" end,
  rust = function(_, dir)
    local crate = root_with("Cargo.toml", dir)
    local out = run_bin()
    return crate and ("cd " .. vim.fn.shellescape(crate) .. " && cargo run") or ("rustc -O %s -o " .. out .. " && " .. out)
  end,
  c = function(_, dir)
    local mk = root_with("Makefile", dir)
    local out = run_bin()
    return mk and ("cd " .. vim.fn.shellescape(mk) .. " && make") or ("gcc -O2 -Wall -Wextra %s -o " .. out .. " -lm && " .. out)
  end,
  cpp = function()
    for _, line in ipairs(vim.api.nvim_buf_get_lines(0, 0, -1, false)) do
      if line:find("^%s*import%s+std%s*;") then return cpp_with_std_module() end
    end
    local out = run_bin()
    return "g++ -std=c++20 -O2 -Wall -Wextra %s -o " .. out .. " && " .. out
  end,
  typst = function() return nil end, -- handled below: live preview instead of a one-off run
}

function M.file()
  local file = vim.api.nvim_buf_get_name(0)
  local ft = vim.bo.filetype
  if file == "" then return vim.notify("Save the file first", vim.log.levels.WARN) end
  vim.cmd("silent update")
  if ft == "typst" then return require("rice.typst").watch() end
  local make = runners[ft]
  if not make then return vim.notify("No runner for file type '" .. ft .. "' (add one in lua/rice/run.lua)", vim.log.levels.WARN) end
  local dir = vim.fs.dirname(file)
  local cmd = make(file, dir):gsub("%%s", function() return vim.fn.shellescape(file) end)
  local input = dir .. "/input.txt"
  if vim.uv.fs_stat(input) and not cmd:find("&& make$") and not cmd:find("cargo run") then cmd = cmd .. " < " .. vim.fn.shellescape(input) end
  local opts = { cwd = dir, interactive = false, auto_close = false, win = { position = "bottom", height = 0.35 } }
  local old = Snacks.terminal.get(cmd, vim.tbl_extend("force", opts, { create = false }))
  if old then
    local buf = old.buf
    old:close()
    if buf and vim.api.nvim_buf_is_valid(buf) then vim.api.nvim_buf_delete(buf, { force = true }) end
  end
  Snacks.terminal(cmd, opts)
end

return M
