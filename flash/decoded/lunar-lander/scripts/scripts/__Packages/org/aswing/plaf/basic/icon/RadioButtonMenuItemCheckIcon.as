class org.aswing.plaf.basic.icon.RadioButtonMenuItemCheckIcon extends org.aswing.plaf.basic.icon.MenuCheckIcon
{
   function RadioButtonMenuItemCheckIcon()
   {
      super();
   }
   function paintIcon(com, g, x, y)
   {
      var _loc1_ = org.aswing.overflow.JMenuItem(com);
      if(_loc1_.isSelected())
      {
         g.fillCircle(new org.aswing.graphics.SolidBrush(org.aswing.ASColor.BLACK),x + 4,y + 5,3,3);
      }
   }
}
