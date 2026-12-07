function SetBounty()
{
   var _loc1_;
   if(num > 0)
   {
      bounty.text = "+" + num;
   }
   else
   {
      bounty.text = num;
      _loc1_ = new Color(bounty);
      _loc1_.setRGB(0);
   }
}
function onEnterFrame()
{
   if(speed > -1)
   {
      _Y = _Y - speed;
      speed -= 0.1;
   }
   ticks++;
   if(ticks > 35)
   {
      removeMovieClip(this);
   }
}
var ticks = 0;
var speed = 1.3;
var num;
SetBounty();
