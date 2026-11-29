-- rustudio built-in health regeneration
local humanoid = script.Parent:WaitForChild("Humanoid")
local REGEN_RATE = 0.01

while humanoid.Parent do
	task.wait(1)
	if humanoid.Health > 0 and humanoid.Health < humanoid.MaxHealth then
		humanoid.Health = math.min(humanoid.MaxHealth, humanoid.Health + humanoid.MaxHealth * REGEN_RATE)
	end
end
