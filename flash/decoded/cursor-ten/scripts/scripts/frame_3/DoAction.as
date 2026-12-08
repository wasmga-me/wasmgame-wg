function randomInt(maxNum)
{
   var _loc1_ = Math.random() * maxNum;
   if(_loc1_ == 0)
   {
      _loc1_ = 1;
   }
   else
   {
      _loc1_ = Math.ceil(_loc1_);
   }
   return _loc1_;
}
_quality = "LOW";
Mouse.show();
this.stop();
