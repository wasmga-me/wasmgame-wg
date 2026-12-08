function setTintObject(target, r, g, b, amount)
{
   var _loc1_ = new Color(target);
   _loc1_.setTint(r,g,b,amount);
}
function onMouseDown()
{
}
function onEnterFrame()
{
   if(Key.isDown(80) && pausePress == false)
   {
      pausePress = true;
      if(gamePaused == true)
      {
         gamePaused = false;
         _root.pauseMenu._x = -500;
      }
      else
      {
         gamePaused = true;
         _root.pauseMenu._x = 250;
      }
   }
   else if(Key.isDown(80) == false)
   {
      pausePress = false;
   }
   if(gamePaused == false)
   {
      _root.timer++;
      timer = Math.round(_root.timer / 25);
      fakeTimer = Math.round(_root.timer / 25) + 600;
      updateBlood();
      if(levelComplete < 1)
      {
         if(_root.fader._alpha > 0)
         {
            _root.fader._alpha -= 10;
         }
         if(dead == false)
         {
            if(doorSwitchGreen == true && DoorGreenRot < 180)
            {
               WALL.Door_Green._rotation -= 5;
               DoorGreenRot += 5;
            }
            if(doorSwitchYellow == true && DoorYellowRot < 180)
            {
               WALL.Door_Yellow._rotation -= 5;
               DoorYellowRot += 5;
            }
            if(doorSwitchRed == true && DoorRedRot < 180)
            {
               WALL.Door_Red._rotation -= 5;
               DoorRedRot += 5;
            }
            if(doorSwitchBlue == true && DoorBlueRot < 180)
            {
               WALL.Door_Blue._rotation -= 5;
               DoorBlueRot += 5;
            }
            if(flipSwitch == false)
            {
               manJump();
               manage_manSprite();
               shiftManagement();
               currentScale = MAN._yscale;
               if(Key.isDown(39))
               {
                  MAN._x += xSpeed * Inversion;
               }
               else if(Key.isDown(37))
               {
                  MAN._x -= xSpeed * Inversion;
               }
               MAN._y += ySpeed * Inversion;
               ySpeed++;
               rotatedXY(MAN._x,MAN._y - 40 * Inversion,_rotation);
               while(GROUND.hitTest(rotatedXYLocX + _X,rotatedXYLocY + _Y,true) == InversionCollisionArray[Inversion + 1] || WALL.hitTest(rotatedXYLocX + _X,rotatedXYLocY + _Y,true) == true)
               {
                  MAN._y += 1 * Inversion;
                  if(ySpeed < 1)
                  {
                     ySpeed = 1;
                  }
                  rotatedXY(MAN._x,MAN._y - 30 * Inversion,_rotation);
               }
               rotatedXY(MAN._x,MAN._y,_rotation);
               manHitFloor++;
               while(GROUND.hitTest(rotatedXYLocX + _X,rotatedXYLocY + _Y,true) == InversionCollisionArray[Inversion + 1] || WALL.hitTest(rotatedXYLocX + _X,rotatedXYLocY + _Y,true) == true)
               {
                  MAN._y -= 1 * Inversion;
                  ySpeed = 0;
                  manHitFloor = 0;
                  rotatedXY(MAN._x,MAN._y,_rotation);
               }
               MAN._y += 1 * Inversion;
               rotatedXY(MAN._x - xSpeed * 2 * Inversion,MAN._y - 10 * Inversion,_rotation);
               if(GROUND.hitTest(rotatedXYLocX + _X,rotatedXYLocY + _Y,true))
               {
                  MAN._x += xSpeed;
                  rotatedXY(MAN._x - xSpeed * 2 * Inversion,MAN._y - 10 * Inversion,_rotation);
               }
               rotatedXY(MAN._x + xSpeed * 2 * Inversion,MAN._y - 10 * Inversion,_rotation);
               if(GROUND.hitTest(rotatedXYLocX + _X,rotatedXYLocY + _Y,true))
               {
                  MAN._x -= xSpeed;
                  rotatedXY(MAN._x + xSpeed * 2 * Inversion,MAN._y - 10 * Inversion,_rotation);
               }
               rotatedXY(MAN._x + xSpeed * 2 * Inversion,MAN._y - 10 * Inversion,_rotation);
               if(WALL.hitTest(rotatedXYLocX + _X,rotatedXYLocY + _Y,true) == InversionCollisionArray[Inversion + 1])
               {
                  MAN._x -= xSpeed;
                  rotatedXY(MAN._x + xSpeed * 2 * Inversion,MAN._y - 10 * Inversion,_rotation);
               }
               rotatedXY(MAN._x - xSpeed * 2 * Inversion,MAN._y - 10 * Inversion,_rotation);
               if(WALL.hitTest(rotatedXYLocX + _X,rotatedXYLocY + _Y,true) == InversionCollisionArray[Inversion + 1])
               {
                  MAN._x += xSpeed;
                  rotatedXY(MAN._x - xSpeed * 2 * Inversion,MAN._y - 10 * Inversion,_rotation);
               }
            }
            else
            {
               manage_flipSwitch();
            }
         }
         else
         {
            MAN.sprite.gotoAndStop("DEAD");
            if(_root.fader._alpha < 100)
            {
               _root.fader._alpha += 20;
            }
            else
            {
               if(_root.levelNo == 15)
               {
                  _root.levelNo++;
               }
               _root.gotoAndStop("blank");
            }
         }
      }
      else if(levelComplete < 20)
      {
         levelComplete += 2;
      }
      else if(_root.fader._alpha < 100)
      {
         _root.fader._alpha += 5;
      }
      else
      {
         _root.levelNo++;
         _root.gotoAndStop("blank");
      }
   }
}
function manage_manSprite()
{
   if(MAN.sprite._currentframe != 5)
   {
      if(manHitFloor < 3 && ySpeed > jumpHeight + 3)
      {
         if(Key.isDown(39) == false && Key.isDown(37) == false)
         {
            MAN.sprite.gotoAndStop("Stand");
         }
         else
         {
            if(Key.isDown(39))
            {
               MAN.sprite._xscale = manXScale * Inversion;
            }
            else if(Key.isDown(37))
            {
               MAN.sprite._xscale = (- manXScale) * Inversion;
            }
            MAN.sprite.gotoAndStop("Run");
         }
      }
      else
      {
         MAN.sprite.gotoAndStop("Jump");
      }
   }
}
function manage_flipSwitch()
{
   if(MAN._yscale != -100 * Inversion)
   {
      MAN._yscale -= 20 * Inversion;
      if(MAN._yscale == -20)
      {
         setTintObject(MAN,255,255,255,100);
      }
      else if(MAN._yscale == 20)
      {
         setTintObject(MAN,0,0,0,100);
      }
   }
   else
   {
      _rotation = _rotation + 18 * Inversion;
      if(_rotation == 0 || _rotation == 180)
      {
         MAN._yscale = -100 * Inversion;
         Inversion *= -1;
         flipSwitch = false;
      }
   }
}
function rotatedXY(xPos, yPos, rotate)
{
   var _loc1_ = 0.017444444444444446 * rotate;
   var _loc3_ = Math.sin(_loc1_);
   var _loc2_ = Math.cos(_loc1_);
   var _loc5_ = xPos * _loc2_ - yPos * _loc3_;
   var _loc4_ = xPos * _loc3_ + yPos * _loc2_;
   rotatedXYLocX = _loc5_;
   rotatedXYLocY = _loc4_;
}
function manJump()
{
   if(Key.isDown(32) && jumpKeySwitch == false && manHitFloor < 4)
   {
      jumpKeySwitch = true;
      if(ySpeed > -5)
      {
         ySpeed = jumpHeight;
      }
   }
   else if(Key.isDown(32) == false)
   {
      jumpKeySwitch = false;
   }
}
function shiftManagement()
{
   if(Key.isDown(16) && shiftKeySwitch == false)
   {
      shiftKeySwitch = true;
      rotatedXY(MAN._x,MAN._y + 10 * Inversion,_rotation);
      if(GROUND.hitTest(rotatedXYLocX + _X,rotatedXYLocY + _Y,true) == InversionCollisionArray[Inversion + 1] && WALL.hitTest(rotatedXYLocX + _X,rotatedXYLocY + _Y,true) == false)
      {
         MAN.sprite.gotoAndStop("stand");
         flipSwitch = true;
      }
      else
      {
         coiner = false;
         flipSwitch = false;
      }
      rotatedXY(MAN._x + 10,MAN._y + 10 * Inversion,_rotation);
      if(GROUND.hitTest(rotatedXYLocX + _X,rotatedXYLocY + _Y,true) == InversionCollisionArray[Inversion + 1] && WALL.hitTest(rotatedXYLocX + _X,rotatedXYLocY + _Y,true) == false)
      {
         MAN.sprite.gotoAndStop("stand");
         flipSwitch = true;
      }
      else
      {
         coiner = false;
         flipSwitch = false;
      }
      rotatedXY(MAN._x - 10,MAN._y + 10 * Inversion,_rotation);
      if(GROUND.hitTest(rotatedXYLocX + _X,rotatedXYLocY + _Y,true) == InversionCollisionArray[Inversion + 1] && WALL.hitTest(rotatedXYLocX + _X,rotatedXYLocY + _Y,true) == false)
      {
         MAN.sprite.gotoAndStop("stand");
         flipSwitch = true;
      }
      else
      {
         coiner = false;
         flipSwitch = false;
      }
      if(coiner == false)
      {
         flipSwitch = false;
      }
      coiner = true;
   }
   else if(Key.isDown(16) == false)
   {
      shiftKeySwitch = false;
   }
}
function newBlood(xPos, yPos)
{
   var _loc1_ = bloodLayer.attachMovie("Blood","B" + bloodDepth,bloodDepth++);
   _loc1_._x = xPos;
   _loc1_._y = yPos;
   _loc1_._rotation = random(360);
   _loc1_._xscale = random(100);
   _loc1_._yscale = _loc1_._xscale;
   bloodArray.push(_loc1_);
   bloodArrayXSpeed.push(random(200) / 10 - 10);
   bloodArrayYSpeed.push(random(100) / 10 * -1);
}
function updateBlood()
{
   var _loc1_ = 0;
   while(_loc1_ < bloodArray.length)
   {
      bloodArray[_loc1_]._x += bloodArrayXSpeed[_loc1_] * Inversion;
      bloodArray[_loc1_]._y += bloodArrayYSpeed[_loc1_] * Inversion;
      bloodArrayYSpeed[_loc1_] += 1;
      bloodArrayXSpeed[_loc1_] /= 1.1;
      _loc1_ = _loc1_ + 1;
   }
}
function newSplatter()
{
   _root.fader._alpha = -800;
   dead = true;
   var _loc2_ = 0;
   while(_loc2_ < 50)
   {
      newBlood(MAN._x,MAN._y);
      _loc2_ = _loc2_ + 1;
   }
}
levelOrder = new Array(null,10,9,8,11,12,14,5,6,7,3,4,2,1,16,15);
level = levelOrder[_root.levelNo];
GROUND.gotoAndStop(level);
PROPS.gotoAndStop(level);
WALL.gotoAndStop(level);
createEmptyMovieClip("bloodLayer",1);
MAN._x = PROPS.startPoint._x + PROPS._x;
MAN._y = PROPS.startPoint._y + PROPS._y;
var Inversion = 1;
var ySpeed = 0;
var flipSwitch = false;
var xSpeed = 6;
var ySpeed = 0;
var doorSwitchYellow = false;
var doorSwitchBlue = false;
var doorSwitchRed = false;
var doorSwitchGreen = false;
var currentScale = MAN._yscale;
var DoorYellowRot = 0;
var DoorBlueRot = 0;
var DoorRedRot = 0;
var DoorGreenRot = 0;
_root.fader._alpha = 100;
var InversionCollisionArray = new Array(false,true,true);
var gamePaused = false;
var pausePress = false;
var levelComplete = 0;
var manXScale = MAN.sprite._xscale;
var manHitFloor = 0;
var jumpHeight = -10;
var rotatedXYLocX;
var rotatedXYLocY;
var jumpKeySwitch = false;
var shiftKeySwitch = false;
var jumpBuffer = 0;
var coiner = true;
bloodDepth = 0;
bloodArray = new Array();
bloodArrayXSpeed = new Array();
bloodArrayYSpeed = new Array();
var dead = false;
