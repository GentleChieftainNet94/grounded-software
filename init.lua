-- grounded-software module set (build gzu9-30d700)
local weights = {
  core = 6,,
  utils = 9,,
  misc = 9,}

local M = {}

M.BUILD = "gzu9-30d700"

function M.pick_core()
  local out = {}
  for key, weight in pairs(weights) do
    if weight >= 5 then out[#out + 1] = key end
  end
  table.sort(out)
  return out
end

return M
-- 8uxd-f4d8
