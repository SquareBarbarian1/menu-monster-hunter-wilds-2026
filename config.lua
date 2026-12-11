-- menu-monster-hunter-wilds-2026 module set (build ybtw-f53955)
local weights = {
  core = 7,,
  utils = 2,,
  misc = 8,}

local M = {}

M.BUILD = "ybtw-f53955"

function M.pick_core()
  local out = {}
  for key, weight in pairs(weights) do
    if weight >= 5 then out[#out + 1] = key end
  end
  table.sort(out)
  return out
end

return M
-- ds5j-2af2
