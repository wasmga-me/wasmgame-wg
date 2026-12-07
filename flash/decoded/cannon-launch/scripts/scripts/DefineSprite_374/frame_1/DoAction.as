this.onEnterFrame = function()
{
   speed = _root.speed;
   if(_X - speed <= -650)
   {
      _X = _X + 650;
   }
   _X = _X - speed;
};
