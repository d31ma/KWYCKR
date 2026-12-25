-- @Service
---@class OrderService
OrderService = {
  -- @Needs
  ---@type OrderClient
  order_client = nil,
  ---@type integer
  status = 0,
  ---@type string
  title = "",
  ---@type integer
  mistakes = 0,
}

---@return nil
function OrderService:send()
  local sent, failure = pcall(self.order_client.send, self.order_client, { name = "", level = 12 })
  self:_show_unless(sent, failure)
end

---@param sent boolean
---@param failure any
---@return nil
function OrderService:_show_unless(sent, failure)
  if not sent then
    self:_show(failure)
  end
end

---@param failure any
---@return Problem
function OrderService:_problem_of(failure)
  return BehaviorError.body_of(failure, Problem) or { title = "", errors = {} }
end

---@param failure any
---@return nil
function OrderService:_show(failure)
  local problem = self:_problem_of(failure)
  self.status = BehaviorError.status_of(failure)
  self.title = problem.title
  self.mistakes = #problem.errors
end
