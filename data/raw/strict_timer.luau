--!strict

export type TimerHandle = {
	Cancel: (self: TimerHandle) -> (),
	IsActive: (self: TimerHandle) -> boolean,
}

local Timer = {}

function Timer.Every(interval: number, callback: (elapsed: number) -> ()): TimerHandle
	local active = true
	local startTime = os.clock()

	task.spawn(function()
		while active do
			task.wait(interval)
			if not active then
				break
			end
			local ok, err = pcall(callback, os.clock() - startTime)
			if not ok then
				warn("[Timer] callback failed:", err)
			end
		end
	end)

	local handle: TimerHandle = {
		Cancel = function(_self: TimerHandle)
			active = false
		end,
		IsActive = function(_self: TimerHandle): boolean
			return active
		end,
	}

	return handle
end

return Timer
