_Y = 370;
obj = ["trampoline","explosives","spikes","trampoline","explosives","spikes","venus","balloon"];
d = 0;
spacing = 450;
currentPos = 0;
this.onEnterFrame = function()
{
   currentPos += _root.speed;
   if(currentPos + offset + _root.speed >= spacing && _root.kitty.done)
   {
      this.attachMovie(obj[random(obj.length)],"o" + d,++d);
      currentPos = 0;
      offset = random(400) - 200;
   }
};
blood = function()
{
   this.attachMovie("blood","b" + d,++d);
   this["b" + d]._x = _root.kitty._x - _X;
};
