stop();
if(!initialized)
{
   sounds = new Array(new Sound(),new Sound(),new Sound(),new Sound());
   sounds[0].attachSound("hit1");
   sounds[1].attachSound("hit2");
   sounds[2].attachSound("hit3");
   sounds[3].attachSound("hit4");
   g = 1;
   xsp = power * Math.cos(rot * 3.141592653589793 / 180);
   ysp = power * Math.sin(rot * 3.141592653589793 / 180);
   bounce = 0.72;
   xdist = 0;
   count = 0;
   setZeroes = function()
   {
      dead = true;
      xsp = 0;
      _root.speed = 0;
      ysp = 0;
      blur = 0;
   };
   this.onEnterFrame = function()
   {
      _root.pos = _Y;
      if(!dead)
      {
         xdist += xsp;
         ysp += g;
         _Y = _Y + ysp;
         _rotation = _rotation + xsp / 4;
      }
      if(_Y > 355)
      {
         if(ysp < 2)
         {
            _root.speed = 0;
            blur = 0;
            xsp = 0;
            dead = true;
            if(!endStick)
            {
               _root.endStick(xdist);
            }
            endStick = true;
         }
         if(!dead)
         {
            sounds[random(4)].start();
            _root.objgen.blood();
            xsp *= bounce;
            ysp = (- ysp) * bounce;
            blur = 2 * xsp;
            this.gotoAndStop(random(3) + 1);
         }
         _Y = 355;
      }
      if(count >= 15)
      {
         done = true;
         _X = 450;
         _root.speed = xsp;
      }
      else
      {
         count++;
         _X = _X + xsp;
      }
   };
   initialized = true;
}
