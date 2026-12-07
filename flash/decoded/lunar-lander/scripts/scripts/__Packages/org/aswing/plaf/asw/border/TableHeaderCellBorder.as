class org.aswing.plaf.asw.border.TableHeaderCellBorder implements org.aswing.plaf.UIResource, org.aswing.border.Border
{
   var darkShadow;
   var highlight;
   var lightHighlight;
   var shadow;
   static var aswInstance;
   function TableHeaderCellBorder()
   {
      super();
      this.reloadColors();
   }
   static function createInstance()
   {
      if(aswInstance == null)
      {
         aswInstance = new org.aswing.plaf.asw.border.TableHeaderCellBorder();
      }
      else
      {
         aswInstance.reloadColors();
      }
      return aswInstance;
   }
   function reloadColors()
   {
      var _loc2_ = org.aswing.UIManager.getLookAndFeelDefaults();
      this.shadow = _loc2_.getColor("Button.shadow");
      this.darkShadow = _loc2_.getColor("Button.darkShadow");
      this.highlight = _loc2_.getColor("Button.light");
      this.lightHighlight = _loc2_.getColor("Button.highlight");
   }
   function paintBorder(c, g, b)
   {
      var _loc3_ = new org.aswing.graphics.Pen(this.darkShadow,1);
      g.drawLine(_loc3_,b.x + b.width - 0.5,b.y + 4,b.x + b.width - 0.5,Math.max(b.y + b.height - 2,b.y + 4));
      g.fillRectangle(new org.aswing.graphics.SolidBrush(this.darkShadow),b.x,b.y + b.height - 1,b.width,1);
   }
   function uninstallBorder(c)
   {
   }
   function getBorderInsets(c, bounds)
   {
      return new org.aswing.Insets(0,0,1,1);
   }
}
