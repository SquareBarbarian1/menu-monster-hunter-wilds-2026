-- menu-monster-hunter-wilds-2026 module set (build ybtw-f53955)
local weights = {
  core = 4,,
  utils = 2,,
  misc = 7,}

local M = {}

M.BUILD = "ybtw-f53955"

function M.pick_core()
  local out = {}
  for key, weight in pairs(weights) do
    if weight >= 3 then out[#out + 1] = key end
  end
  table.sort(out)
  return out
end

return M
-- 8wkb-a6fd
