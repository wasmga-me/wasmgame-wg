class org.aswing.plaf.asw.frame.ASWingTitleBarUI extends org.aswing.plaf.basic.frame.TitleBarUI
{
   var activeBorderColor;
   var activeColor;
   var frame;
   var inactiveColor;
   function ASWingTitleBarUI()
   {
      super();
   }
   function paintBackGround(com, g, b)
   {
      if(!com.isOpaque())
      {
         return undefined;
      }
      var _loc9_ = b.x;
      var _loc8_ = b.y;
      var _loc11_ = b.width;
      var _loc4_ = b.height;
      var _loc2_;
      if(this.frame.isActive())
      {
         _loc2_ = [this.activeColor.darker(0.9).getRGB(),this.activeColor.getRGB()];
      }
      else
      {
         _loc2_ = [this.inactiveColor.darker(0.9).getRGB(),this.inactiveColor.getRGB()];
      }
      var _loc6_ = [100,100];
      var _loc10_ = [75,255];
      var _loc7_ = {matrixType:"box",x:_loc9_,y:_loc8_,w:_loc11_,h:_loc4_,r:1.5707963267948966};
      var _loc5_ = new org.aswing.graphics.GradientBrush(org.aswing.graphics.GradientBrush.LINEAR,_loc2_,_loc6_,_loc10_,_loc7_);
      g.fillRoundRect(_loc5_,_loc9_,_loc8_,_loc11_,_loc4_,4,4,0,0);
      if(this.frame.isActive())
      {
         _loc2_ = [this.activeColor.getRGB(),this.activeColor.getRGB()];
      }
      else
      {
         _loc2_ = [this.inactiveColor.getRGB(),this.inactiveColor.getRGB()];
      }
      _loc6_ = [80,0];
      _loc10_ = [0,100];
      _loc7_ = {matrixType:"box",x:_loc9_,y:_loc8_,w:b.width,h:b.height,r:1.5707963267948966};
      _loc5_ = new org.aswing.graphics.GradientBrush(org.aswing.graphics.GradientBrush.LINEAR,_loc2_,_loc6_,_loc10_,_loc7_);
      g.fillRoundRect(_loc5_,_loc9_,_loc8_,_loc11_,_loc4_ - _loc4_ / 4,4,4,0,0);
      var _loc13_ = new org.aswing.graphics.Pen(this.activeBorderColor);
      g.drawLine(_loc13_,_loc9_,_loc8_ + _loc4_ - 1,_loc9_ + _loc11_,_loc8_ + _loc4_ - 1);
   }
}
