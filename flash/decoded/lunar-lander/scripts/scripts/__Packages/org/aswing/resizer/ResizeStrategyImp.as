class org.aswing.resizer.ResizeStrategyImp implements org.aswing.resizer.ResizeStrategy
{
   var hSign;
   var wSign;
   function ResizeStrategyImp(wSign, hSign)
   {
      this.wSign = wSign;
      this.hSign = hSign;
   }
   function getBounds(com, movedX, movedY)
   {
      var _loc2_ = com.getBounds();
      var _loc8_ = com.getMinimumSize();
      var _loc5_ = com.getMaximumSize();
      if(_loc8_ == undefined)
      {
         _loc8_ = new org.aswing.geom.Dimension(0,0);
      }
      if(_loc5_ == undefined)
      {
         _loc5_ = new org.aswing.geom.Dimension(1.7976931348623157e+308,1.7976931348623157e+308);
      }
      var _loc7_;
      var _loc6_;
      var _loc3_;
      var _loc4_;
      if(this.wSign == 0)
      {
         _loc3_ = _loc2_.width;
      }
      else
      {
         _loc3_ = _loc2_.width + this.wSign * movedX;
         _loc3_ = Math.min(_loc5_.width,Math.max(_loc8_.width,_loc3_));
      }
      if(this.wSign < 0)
      {
         _loc7_ = _loc2_.x + (_loc2_.width - _loc3_);
      }
      else
      {
         _loc7_ = _loc2_.x;
      }
      if(this.hSign == 0)
      {
         _loc4_ = _loc2_.height;
      }
      else
      {
         _loc4_ = _loc2_.height + this.hSign * movedY;
         _loc4_ = Math.min(_loc5_.height,Math.max(_loc8_.height,_loc4_));
      }
      if(this.hSign < 0)
      {
         _loc6_ = _loc2_.y + (_loc2_.height - _loc4_);
      }
      else
      {
         _loc6_ = _loc2_.y;
      }
      _loc7_ = Math.round(_loc7_);
      _loc6_ = Math.round(_loc6_);
      _loc3_ = Math.round(_loc3_);
      _loc4_ = Math.round(_loc4_);
      return new org.aswing.geom.Rectangle(_loc7_,_loc6_,_loc3_,_loc4_);
   }
}
