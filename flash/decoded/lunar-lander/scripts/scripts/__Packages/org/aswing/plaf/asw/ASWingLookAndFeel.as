class org.aswing.plaf.asw.ASWingLookAndFeel extends org.aswing.plaf.basic.BasicLookAndFeel
{
   function ASWingLookAndFeel()
   {
      super();
   }
   function initClassDefaults(table)
   {
      super.initClassDefaults(table);
      var _loc2_ = [];
      table.putDefaults(_loc2_);
   }
   function initComponentDefaults(table)
   {
      super.initComponentDefaults(table);
      var _loc4_ = new org.aswing.plaf.ASColorUIResource(15198181);
      var _loc2_ = ["Button.background",_loc4_,"Button.border",org.aswing.plaf.asw.border.ButtonBorder];
      table.putDefaults(_loc2_);
      _loc2_ = ["ToggleButton.border",org.aswing.plaf.asw.border.ButtonBorder];
      table.putDefaults(_loc2_);
      _loc2_ = ["RadioButton.icon",org.aswing.plaf.basic.icon.RadioButtonIcon];
      table.putDefaults(_loc2_);
      _loc2_ = ["CheckBox.icon",org.aswing.plaf.basic.icon.CheckBoxIcon];
      table.putDefaults(_loc2_);
      _loc2_ = ["ScrollBar.thumb",_loc4_];
      table.putDefaults(_loc2_);
      _loc2_ = ["Frame.activeCaption",new org.aswing.plaf.ASColorUIResource(16250871),"Frame.activeCaptionText",table["get"]("activeCaptionText"),"Frame.activeCaptionBorder",new org.aswing.plaf.ASColorUIResource(12632256),"Frame.inactiveCaption",new org.aswing.plaf.ASColorUIResource(15198183),"Frame.inactiveCaptionText",table["get"]("inactiveCaptionText"),"Frame.inactiveCaptionBorder",new org.aswing.plaf.ASColorUIResource(8947848),"Frame.titleBarUI",org.aswing.plaf.asw.frame.ASWingTitleBarUI,"Frame.border",org.aswing.plaf.asw.border.FrameBorder];
      table.putDefaults(_loc2_);
      _loc2_ = ["TabbedPane.shadow",table.getColor("controlShadow"),"TabbedPane.darkShadow",table.getColor("controlDkShadow"),"TabbedPane.light",table.getColor("controlHighlight"),"TabbedPane.highlight",table.getColor("controlLtHighlight")];
      table.putDefaults(_loc2_);
      _loc2_ = ["TableHeader.background",_loc4_,"TableHeader.opaque",true,"TableHeader.cellBorder",org.aswing.plaf.asw.border.TableHeaderCellBorder];
      table.putDefaults(_loc2_);
      _loc2_ = ["Slider.thumb",_loc4_];
      table.putDefaults(_loc2_);
   }
}
