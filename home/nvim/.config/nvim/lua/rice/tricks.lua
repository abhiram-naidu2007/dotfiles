-- Every Vim command and key worth knowing, searchable by what it does.
-- <F1> (also while typing) or <Space>tl lists them all; <Space>tt and the start screen show one to
-- practise: use it ten times today.
-- The list itself is ~/.local/share/rice/keys.tsv (section <tab> keys <tab> what), the same file
-- behind Super+/ and `cheat`: add a line there and it shows up in all three.
local M = {}

local FILE = vim.fn.expand("~/.local/share/rice/keys.tsv")

-- rows of the given sections: { keys, what, section }
local function rows(sections)
  local out = {}
  local f = io.open(FILE)
  if not f then return out end
  for line in f:lines() do
    local section, keys, what = line:match("^([^\t]+)\t([^\t]+)\t([^\t]+)$")
    if section and sections[section] then out[#out + 1] = { keys, what, section } end
  end
  f:close()
  return out
end

function M.random()
  local list = rows({ vim = true })
  if #list == 0 then return "Space t k", "the Neovim guide (keys.tsv was not found)" end
  local t = list[math.random(#list)]
  return t[1], t[2]
end

function M.show()
  local keys, what = M.random()
  vim.notify(what, vim.log.levels.INFO, { title = keys, timeout = 8000 })
end

function M.pick()
  local items = {}
  for i, t in ipairs(rows({ nvim = true, vim = true })) do
    items[i] = { idx = i, text = t[1] .. "  " .. t[2], keys = t[1], what = t[2] }
  end
  Snacks.picker.pick({
    title = "Vim commands and keys",
    items = items,
    layout = { preset = "select" },
    format = function(item) return { { ("%-30s"):format(item.keys), "SnacksPickerSpecial" }, { item.what } } end,
    confirm = function(picker, item)
      picker:close()
      if item then vim.notify(item.what, vim.log.levels.INFO, { title = item.keys, timeout = 8000 }) end
    end,
  })
end

math.randomseed(os.time())
return M
