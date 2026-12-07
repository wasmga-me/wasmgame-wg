class org.aswing.plaf.asw.ASWingGraphicsUtils
{
   function ASWingGraphicsUtils()
   {
   }
   static function drawControlBackground(g, b, bgColor, direction)
   {
      g.fillRectangle(new org.aswing.graphics.SolidBrush(bgColor),b.x,b.y,b.width,b.height);
      var _loc8_ = b.x;
      var _loc6_ = b.y;
      var _loc9_ = b.width;
      var _loc7_ = b.height;
      var _loc5_ = [16777215,16777215];
      var _loc3_ = [75,0];
      var _loc10_ = [0,100];
      var _loc4_ = {matrixType:"box",x:_loc8_,y:_loc6_,w:_loc9_,h:_loc7_,r:direction};
      var _loc2_ = new org.aswing.graphics.GradientBrush(org.aswing.graphics.GradientBrush.LINEAR,_loc5_,_loc3_,_loc10_,_loc4_);
      g.fillRectangle(_loc2_,_loc8_,_loc6_,_loc9_,_loc7_);
   }
   static function fillGradientRect(g, b, c1, c2, direction, ratios)
   {
      var _loc8_ = b.x;
      var _loc6_ = b.y;
      var _loc10_ = b.width;
      var _loc7_ = b.height;
      var _loc5_ = [c1.getRGB(),c2.getRGB()];
      var _loc3_ = [c1.getAlpha(),c2.getAlpha()];
      if(ratios == undefined)
      {
         ratios = [0,255];
      }
      var _loc4_ = {matrixType:"box",x:_loc8_,y:_loc6_,w:_loc10_,h:_loc7_,r:direction};
      var _loc2_ = new org.aswing.graphics.GradientBrush(org.aswing.graphics.GradientBrush.LINEAR,_loc5_,_loc3_,ratios,_loc4_);
      g.fillRectangle(_loc2_,_loc8_,_loc6_,_loc10_,_loc7_);
   }
}
