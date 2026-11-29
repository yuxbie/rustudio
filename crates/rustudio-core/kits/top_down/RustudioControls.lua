-- rustudio built-in top-down controls and camera
local Players = game:GetService("Players")
local UserInputService = game:GetService("UserInputService")
local RunService = game:GetService("RunService")

local player = Players.LocalPlayer
local camera = workspace.CurrentCamera

local height, MIN_HEIGHT, MAX_HEIGHT = 40, 12, 120
local TILT = math.rad(-75)
local STICK_DEADZONE = 0.15
local stickMove = Vector2.zero

local function down(key)
	return UserInputService:IsKeyDown(key) and 1 or 0
end

UserInputService.InputChanged:Connect(function(input)
	if input.UserInputType == Enum.UserInputType.MouseWheel then
		height = math.clamp(height - input.Position.Z * 4, MIN_HEIGHT, MAX_HEIGHT)
	elseif input.UserInputType == Enum.UserInputType.Gamepad1 and input.KeyCode == Enum.KeyCode.Thumbstick1 then
		local stick = Vector2.new(input.Position.X, input.Position.Y)
		stickMove = stick.Magnitude < STICK_DEADZONE and Vector2.zero or stick
	end
end)

RunService.RenderStepped:Connect(function()
	local character = player.Character
	local humanoid = character and character:FindFirstChildOfClass("Humanoid")
	local root = character and character:FindFirstChild("HumanoidRootPart")
	if not humanoid or not root then
		return
	end

	camera = workspace.CurrentCamera or camera
	camera.CameraType = Enum.CameraType.Scriptable

	local forward = down(Enum.KeyCode.W) - down(Enum.KeyCode.S) + stickMove.Y
	local right = down(Enum.KeyCode.D) - down(Enum.KeyCode.A) + stickMove.X
	local direction = Vector3.new(right, 0, -forward)
	if direction.Magnitude > 1 then
		direction = direction.Unit
	end
	humanoid:Move(direction, false)
	humanoid.Jump = UserInputService:IsKeyDown(Enum.KeyCode.Space)

	local focus = root.Position
	camera.CFrame = CFrame.new(focus) * CFrame.Angles(TILT, 0, 0) * CFrame.new(0, 0, height)
end)
