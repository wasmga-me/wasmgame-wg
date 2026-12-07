class org.aswing.plaf.ComponentUI
{
   function ComponentUI()
   {
   }
   static function fillRectBackGround(c, g, b)
   {
      var _loc2_ = c.getBackground() != null ? c.getBackground() : org.aswing.ASColor.WHITE;
      g.fillRectangle(new org.aswing.graphics.SolidBrush(_loc2_),b.x,b.y,b.width,b.height);
   }
   function installUI(c)
   {
   }
   function uninstallUI(c)
   {
   }
   function create(c)
   {
   }
   function paint(c, g, b)
   {
      this.paintBackGround(c,g,b);
      this.paintFocusIfItsFocusOwner(c);
   }
   function paintFocus(c, g)
   {
      var _loc2_ = c.getSize();
      g.drawRectangle(new org.aswing.graphics.Pen(this.getDefaultFocusColorInner(),1),0.5,0.5,_loc2_.width - 1,_loc2_.height - 1);
      g.drawRectangle(new org.aswing.graphics.Pen(this.getDefaultFocusColorOutter(),1),1.5,1.5,_loc2_.width - 3,_loc2_.height - 3);
   }
   function getDefaultFocusColorInner()
   {
      return org.aswing.UIManager.getColor("focusInner");
   }
   function getDefaultFocusColorOutter()
   {
      return org.aswing.UIManager.getColor("focusOutter");
   }
   function clearFocus(c)
   {
      c.clearFocusGraphics();
   }
   function paintFocusIfItsFocusOwner(c)
   {
      if(c.isFocusOwner() && org.aswing.FocusManager.getCurrentManager().isTraversing())
      {
         this.paintFocus(c,c.getFocusGraphics());
      }
   }
   function paintBackGround(c, g, b)
   {
      if(c.isOpaque())
      {
         this.fillBackGround(c,g,b);
      }
   }
   function fillBackGround(c, g, b)
   {
      fillRectBackGround(c,g,b);
   }
   function getPreferredSize(c)
   {
      return null;
   }
   function getMinimumSize(c)
   {
      return this.getPreferredSize(c);
   }
   function getMaximumSize(c)
   {
      return this.getPreferredSize(c);
   }
}
