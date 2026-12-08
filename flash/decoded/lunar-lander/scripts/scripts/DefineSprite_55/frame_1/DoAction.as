function update()
{
   var _loc3_ = _root.myLander.velocity.y;
   var _loc5_ = Math.round(_loc3_);
   var _loc4_ = Math.round(_loc3_ * 10) / 10;
   if(_loc3_ > 0)
   {
      isPositive = true;
   }
   else
   {
      isPositive = false;
   }
   if(isPositive)
   {
      nbrString = "+";
   }
   else
   {
      nbrString = "";
   }
   if(_loc5_ == _loc4_)
   {
      nbrString += _loc5_ + ".0";
   }
   else
   {
      nbrString += _loc4_;
   }
   this.vY_txt.text = nbrString;
}
stop();
var isPositive;
var nbrString;
