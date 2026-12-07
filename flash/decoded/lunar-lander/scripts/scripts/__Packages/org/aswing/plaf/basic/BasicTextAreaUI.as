class org.aswing.plaf.basic.BasicTextAreaUI extends org.aswing.plaf.basic.BasicTextComponentUI
{
   var highlight;
   var shadow;
   static var textUI;
   function BasicTextAreaUI()
   {
      super();
      this.highlight = org.aswing.UIManager.getColor("TextArea.highlight");
      this.shadow = org.aswing.UIManager.getColor("TextArea.shadow");
   }
   static function createInstance(c)
   {
      if(textUI == null)
      {
         textUI = new org.aswing.plaf.basic.BasicTextAreaUI();
      }
      return textUI;
   }
   function getPropertyPrefix()
   {
      return "TextArea.";
   }
   function paint(c, g, r)
   {
      super.paint(c,g,r);
   }
   function paintBackGround(c, g, r)
   {
      var _loc8_;
      var _loc6_;
      var _loc9_;
      var _loc7_;
      var _loc5_;
      var _loc3_;
      var _loc10_;
      var _loc4_;
      var _loc2_;
      if(c.isOpaque() && c.isEnabled())
      {
         _loc8_ = r.x;
         _loc6_ = r.y;
         _loc9_ = r.width;
         _loc7_ = r.height;
         g.fillRectangle(new org.aswing.graphics.SolidBrush(c.getBackground()),_loc8_,_loc6_,_loc9_,_loc7_);
         _loc5_ = [c.getBackground().getRGB(),c.getBackground().getRGB()];
         _loc3_ = [50,0];
         _loc10_ = [0,100];
         _loc4_ = {matrixType:"box",x:_loc8_,y:_loc6_,w:_loc9_,h:_loc7_,r:1.5707963267948966};
         _loc2_ = new org.aswing.graphics.GradientBrush(org.aswing.graphics.GradientBrush.LINEAR,_loc5_,_loc3_,_loc10_,_loc4_);
         g.fillRectangle(_loc2_,_loc8_,_loc6_,_loc9_,_loc7_);
      }
   }
   function getPreferredSize(c)
   {
      return null;
   }
}
