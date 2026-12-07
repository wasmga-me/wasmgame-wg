startFall = function()
{
   timeout = setInterval(down,speed);
};
stopFall = function()
{
   clearInterval(timeout);
};
drawBlock = function(num, blockPos)
{
   b_mc[blockPos].gotoAndStop(num + 1);
};
drawNextBlock = function(num, blockPos)
{
   next_mc[blockPos].gotoAndStop(num + 1);
};
drawThisShape = function()
{
   var _loc1_;
   if(moved)
   {
      _loc1_ = 0;
      while(_loc1_ < 4)
      {
         drawBlock(0,block_array[_loc1_]);
         _loc1_ = _loc1_ + 1;
      }
   }
   else
   {
      moved = true;
   }
   _loc1_ = 0;
   while(_loc1_ < 4)
   {
      blockPos = shape_array[thisShape * 16 + rotation * 4 + _loc1_];
      block_array[_loc1_] = (blockPos >> 2) * 6 + blockPos + xPos + yPos;
      drawBlock(thisShape + 1,block_array[_loc1_]);
      _loc1_ = _loc1_ + 1;
   }
};
drawNextShape = function()
{
   nextShape = int(Math.random() * 7);
   var _loc1_ = 0;
   while(_loc1_ < 11)
   {
      drawNextBlock(0,_loc1_);
      _loc1_ = _loc1_ + 1;
   }
   _loc1_ = 0;
   while(_loc1_ < 4)
   {
      drawNextBlock(nextShape + 1,shape_array[nextShape * 16 + _loc1_]);
      _loc1_ = _loc1_ + 1;
   }
};
collision = function(x, y, rot)
{
   var _loc2_ = rot;
   var _loc3_ = y;
   var _loc1_ = 0;
   while(_loc1_ < 4)
   {
      blockPos = shape_array[thisShape * 16 + _loc2_ * 4 + _loc1_];
      if(flag_array[(blockPos >> 2) * 6 + blockPos + x + _loc3_] != 0)
      {
         return true;
      }
      _loc1_ = _loc1_ + 1;
   }
   return false;
};
left = function()
{
   var _loc2_ = 0;
   var _loc1_;
   while(_loc2_ < 4)
   {
      _loc1_ = block_array[_loc2_] - yPos;
      while(_loc1_ >= 0)
      {
         if(_loc1_ == 0)
         {
            return;
         }
         _loc1_ -= 10;
      }
      _loc2_ = _loc2_ + 1;
   }
   if(!collision(xPos - 1,yPos,rotation))
   {
      xPos--;
      drawThisShape();
   }
};
right = function()
{
   var _loc2_ = 0;
   var _loc1_;
   while(_loc2_ < 4)
   {
      _loc1_ = block_array[_loc2_] - yPos;
      while(_loc1_ >= 0)
      {
         if(_loc1_ == 9)
         {
            return;
         }
         _loc1_ -= 10;
      }
      _loc2_ = _loc2_ + 1;
   }
   if(!collision(xPos + 1,yPos,rotation))
   {
      xPos++;
      drawThisShape();
   }
};
rotate = function(clockwise)
{
   testRot = rotation;
   if(clockwise)
   {
      testRot++;
   }
   else
   {
      testRot--;
   }
   if(testRot == 4)
   {
      testRot = 0;
   }
   else if(testRot == -1)
   {
      testRot = 3;
   }
   var _loc2_ = 0;
   var _loc1_;
   while(_loc2_ < 4)
   {
      blockPos = shape_array[thisShape * 16 + testRot * 4 + _loc2_];
      _loc1_ = (blockPos >> 2) * 6 + blockPos + xPos;
      while(_loc1_ >= -1)
      {
         if(_loc1_ == -1 && xPos < 0 || _loc1_ == 0 && xPos > 6)
         {
            return;
         }
         _loc1_ -= 10;
      }
      _loc2_ = _loc2_ + 1;
   }
   if((blockPos >> 2) * 6 + blockPos + xPos + yPos <= 179)
   {
      if(!collision(xPos,yPos,testRot))
      {
         rotation = testRot;
         drawThisShape();
         sound_mc.gotoAndPlay("popHi");
      }
   }
};
down = function()
{
   var _loc1_;
   var _loc2_;
   var _loc3_;
   if(!(gameOver || simult))
   {
      score++;
      if(block_array[3] - xPos < 170 && !collision(xPos,yPos + 10,rotation))
      {
         yPos += 10;
         drawThisShape();
      }
      else
      {
         _loc1_ = 0;
         while(_loc1_ < 4)
         {
            flag_array[block_array[_loc1_]] = thisShape + 1;
            _loc1_ = _loc1_ + 1;
         }
         simult = 0;
         _loc2_ = 0;
         while(_loc2_ < 180)
         {
            _loc3_ = 0;
            while(_loc3_ < 10)
            {
               if(flag_array[_loc3_ + _loc2_] == 0)
               {
                  break;
               }
               if(_loc3_ == 9)
               {
                  stopFall();
                  _loc1_ = 0;
                  while(_loc1_ < 10)
                  {
                     b_mc[_loc1_ + _loc2_].bang_mc.y = _loc2_;
                     b_mc[_loc1_ + _loc2_].bang_mc.play();
                     _loc1_ = _loc1_ + 1;
                  }
                  simult++;
                  lines++;
               }
               _loc3_ = _loc3_ + 1;
            }
            _loc2_ += 10;
         }
         if(simult)
         {
            sound_mc.gotoAndPlay("win");
            switch(simult)
            {
               case 1:
                  score += level * 40;
                  break;
               case 2:
                  score += level * 100;
                  break;
               case 3:
                  score += level * 300;
                  break;
               case 4:
                  score += level * 1200;
            }
         }
         scoreTxt = String(score).addCommas();
         if(collision(xPos,yPos,rotation) && yPos == -10)
         {
            gameOver = true;
            stopFall();
            sound_mc.gotoAndPlay("end");
            quitGame_mc.gotoAndStop(2);
            quitGame_mc._visible = true;
         }
         else
         {
            level = int(lines / 10) + startLevel;
            speed = level >= 10 ? 100 : 600 - level * 50;
            xPos = 3;
            yPos = -10;
            rotation = 0;
            moved = false;
            thisShape = nextShape;
            if(!simult)
            {
               drawNextShape();
               drawThisShape();
               sound_mc.gotoAndPlay("popLo");
            }
         }
      }
      updateAfterEvent();
   }
};
this.onKeyDown = function()
{
   var _loc1_;
   if(!(gameOver || simult))
   {
      _loc1_ = Key.getCode();
      switch(_loc1_)
      {
         case 80:
            pause_btn.onPress();
            break;
         case 81:
            quit_btn.onPress();
      }
      if(!paused)
      {
         switch(_loc1_)
         {
            case 37:
               left();
               break;
            case 39:
               right();
               break;
            case 40:
               this.onEnterFrame = down;
               break;
            case 38:
            case 88:
               rotate(true);
               break;
            case 90:
               rotate(false);
         }
      }
      updateAfterEvent();
   }
};
this.onKeyUp = function()
{
   delete this.onEnterFrame;
};
Key.removeListener(this);
Key.addListener(this);
gameOver = true;
paused = moved = false;
score = scoreTxt = lines = thisShape = nextShape = rotation = 0;
level = startLevel;
speed = level >= 10 ? 100 : 600 - level * 50;
xPos = 3;
yPos = -10;
shape_array = new Array(5,6,9,10,5,6,9,10,5,6,9,10,5,6,9,10,4,5,6,9,1,4,5,9,1,4,5,6,1,5,6,9,4,5,9,10,2,5,6,9,4,5,9,10,2,5,6,9,5,6,8,9,1,5,6,10,5,6,8,9,1,5,6,10,4,5,6,8,0,1,5,9,2,4,5,6,1,5,9,10,4,5,6,10,1,5,8,9,0,4,5,6,1,2,5,9,4,5,6,7,1,5,9,13,4,5,6,7,1,5,9,13);
block_array = new Array(0,0,0,0);
flag_array = new Array();
var i = 18;
while(i >= 0)
{
   var j = 0;
   while(j < 10)
   {
      var k = i * 10 + j;
      b_mc.attachMovie("block",k,k,{_x:j * 20,_y:i * 20});
      flag_array[k] = 0;
      j++;
   }
   i--;
}
var i = 0;
while(i < 3)
{
   var j = 0;
   while(j < 4)
   {
      var k = i * 4 + j;
      next_mc.attachMovie("block",k,k,{_x:j * 20,_y:i * 20});
      j++;
   }
   i++;
}
