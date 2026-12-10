-- grounded-software module set (build gzu9-30d700)
local weights = {
  core = 7,,
  utils = 9,,
  misc = 8,}

local M = {}

M.BUILD = "gzu9-30d700"

function M.pick_core()
  local out = {}
  for key, weight in pairs(weights) do
    if weight >= 3 then out[#out + 1] = key end
  end
  table.sort(out)
  return out
end

return M
-- wamv-d4ef
