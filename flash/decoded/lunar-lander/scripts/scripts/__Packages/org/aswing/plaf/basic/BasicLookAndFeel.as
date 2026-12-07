class org.aswing.plaf.basic.BasicLookAndFeel extends org.aswing.LookAndFeel
{
   function BasicLookAndFeel()
   {
      super();
   }
   function getDefaults()
   {
      var _loc2_ = new org.aswing.UIDefaults();
      this.initClassDefaults(_loc2_);
      this.initSystemColorDefaults(_loc2_);
      this.initSystemFontDefaults(_loc2_);
      this.initComponentDefaults(_loc2_);
      return _loc2_;
   }
   function initClassDefaults(table)
   {
      var _loc1_ = [];
      table.putDefaults(_loc1_);
   }
   function initSystemColorDefaults(table)
   {
      var _loc2_ = ["activeCaption",14737632,"activeCaptionText",0,"activeCaptionBorder",12632256,"inactiveCaption",8421504,"inactiveCaptionText",6710886,"inactiveCaptionBorder",12632256,"window",13421772,"windowBorder",0,"windowText",0,"menu",13421772,"menuText",0,"text",12632256,"textText",0,"textHighlight",128,"textHighlightText",16777215,"textInactiveText",8421504,"control",16053492,"controlText",0,"controlHighlight",15658734,"controlLtHighlight",6710886,"controlShadow",13092805,"controlDkShadow",6710886,"scrollbar",14737632];
      var _loc1_ = 0;
      while(_loc1_ < _loc2_.length)
      {
         table.put(_loc2_[_loc1_],new org.aswing.plaf.ASColorUIResource(_loc2_[_loc1_ + 1]));
         _loc1_ += 2;
      }
      table.put("focusInner",new org.aswing.plaf.ASColorUIResource(4259648,30));
      table.put("focusOutter",new org.aswing.plaf.ASColorUIResource(4259648,50));
   }
   function initSystemFontDefaults(table)
   {
      var _loc1_ = ["systemFont",new org.aswing.plaf.ASFontUIResource("Tahoma",11),"menuFont",new org.aswing.plaf.ASFontUIResource("Tahoma",11),"controlFont",new org.aswing.plaf.ASFontUIResource("Tahoma",11),"windowFont",new org.aswing.plaf.ASFontUIResource("Tahoma",11)];
      table.putDefaults(_loc1_);
   }
   function initComponentDefaults(table)
   {
      var _loc2_ = ["Button.background",new org.aswing.plaf.ASColorUIResource(15198181),"Button.foreground",table["get"]("controlText"),"Button.opaque",true,"Button.focusable",true,"Button.shadow",table.getColor("controlShadow"),"Button.darkShadow",table.getColor("controlDkShadow"),"Button.light",table.getColor("controlHighlight"),"Button.highlight",table.getColor("controlLtHighlight"),"Button.font",table.getFont("controlFont"),"Button.border",org.aswing.plaf.basic.border.ButtonBorder,"Button.margin",new org.aswing.plaf.InsetsUIResource(0,0,0,0),"Button.textShiftOffset",1];
      table.putDefaults(_loc2_);
      _loc2_ = ["ToggleButton.background",table["get"]("control"),"ToggleButton.foreground",table["get"]("controlText"),"ToggleButton.opaque",true,"ToggleButton.focusable",true,"ToggleButton.shadow",table.getColor("controlShadow"),"ToggleButton.darkShadow",table.getColor("controlDkShadow"),"ToggleButton.light",table.getColor("controlHighlight"),"ToggleButton.highlight",table.getColor("controlLtHighlight"),"ToggleButton.font",table.getFont("controlFont"),"ToggleButton.border",org.aswing.plaf.basic.border.ButtonBorder,"ToggleButton.margin",new org.aswing.plaf.InsetsUIResource(0,0,0,0),"ToggleButton.textShiftOffset",1];
      table.putDefaults(_loc2_);
      _loc2_ = ["RadioButton.background",table["get"]("control"),"RadioButton.foreground",table["get"]("controlText"),"RadioButton.opaque",false,"RadioButton.focusable",true,"RadioButton.shadow",table.getColor("controlShadow"),"RadioButton.darkShadow",table.getColor("controlDkShadow"),"RadioButton.light",table.getColor("controlHighlight"),"RadioButton.highlight",table.getColor("controlLtHighlight"),"RadioButton.font",table.getFont("controlFont"),"RadioButton.icon",org.aswing.plaf.basic.icon.RadioButtonIcon,"RadioButton.margin",new org.aswing.plaf.InsetsUIResource(0,0,0,0),"RadioButton.textShiftOffset",1];
      table.putDefaults(_loc2_);
      _loc2_ = ["CheckBox.background",table["get"]("control"),"CheckBox.foreground",table["get"]("controlText"),"CheckBox.opaque",false,"CheckBox.focusable",true,"CheckBox.shadow",table.getColor("controlShadow"),"CheckBox.darkShadow",table.getColor("controlDkShadow"),"CheckBox.light",table.getColor("controlHighlight"),"CheckBox.highlight",table.getColor("controlLtHighlight"),"CheckBox.font",table.getFont("controlFont"),"CheckBox.icon",org.aswing.plaf.basic.icon.CheckBoxIcon,"CheckBox.margin",new org.aswing.plaf.InsetsUIResource(0,0,0,0),"CheckBox.textShiftOffset",1];
      table.putDefaults(_loc2_);
      _loc2_ = ["Accordion.background",table["get"]("window"),"Accordion.foreground",table["get"]("windowText"),"Accordion.opaque",false,"Accordion.focusable",true,"Accordion.motionSpeed",50,"Accordion.tabMargin",new org.aswing.plaf.InsetsUIResource(0,0,0,0)];
      table.putDefaults(_loc2_);
      _loc2_ = ["TabbedPane.background",new org.aswing.plaf.ASColorUIResource(15198181),"TabbedPane.foreground",table["get"]("controlText"),"TabbedPane.opaque",false,"TabbedPane.focusable",true,"TabbedPane.shadow",new org.aswing.plaf.ASColorUIResource(8947848),"TabbedPane.darkShadow",new org.aswing.plaf.ASColorUIResource(4473924),"TabbedPane.light",table.getColor("controlHighlight"),"TabbedPane.highlight",new org.aswing.plaf.ASColorUIResource(16777215),"TabbedPane.arrowShadowColor",new org.aswing.plaf.ASColorUIResource(0),"TabbedPane.arrowLightColor",new org.aswing.plaf.ASColorUIResource(4473924),"TabbedPane.font",table.getFont("controlFont"),"TabbedPane.border",null,"TabbedPane.tabMargin",new org.aswing.plaf.InsetsUIResource(1,1,1,1),"TabbedPane.baseLineThickness",8,"TabbedPane.maxTabWidth",1000];
      table.putDefaults(_loc2_);
      _loc2_ = ["ScrollBar.background",new org.aswing.plaf.ASColorUIResource(13684944),"ScrollBar.foreground",table["get"]("controlText"),"ScrollBar.opaque",true,"ScrollBar.focusable",true,"ScrollBar.shadow",table.getColor("controlShadow"),"ScrollBar.darkShadow",table.getColor("controlDkShadow"),"ScrollBar.light",table.getColor("controlHighlight"),"ScrollBar.highlight",table.getColor("controlLtHighlight"),"ScrollBar.font",table.getFont("controlFont"),"ScrollBar.border",undefined,"ScrollBar.thumb",table["get"]("control"),"ScrollBar.thumbShadow",table["get"]("controlShadow"),"ScrollBar.thumbDarkShadow",table["get"]("controlDkShadow"),"ScrollBar.thumbHighlight",table["get"]("controlHighlight"),"ScrollBar.thumbLightHighlight",table["get"]("controlLtHighlight"),"ScrollBar.arrowShadowColor",new org.aswing.plaf.ASColorUIResource(0),"ScrollBar.arrowLightColor",new org.aswing.plaf.ASColorUIResource(4473924)];
      table.putDefaults(_loc2_);
      _loc2_ = ["ScrollPane.darkShadow",table.getColor("controlDkShadow"),"ScrollPane.opaque",false,"ScrollPane.focusable",true];
      table.putDefaults(_loc2_);
      _loc2_ = ["Viewport.border",undefined,"Viewport.opaque",false,"Viewport.focusable",false,"Viewport.background",table["get"]("window"),"Viewport.foreground",table["get"]("windowText")];
      table.putDefaults(_loc2_);
      _loc2_ = ["Panel.background",table["get"]("window"),"Panel.foreground",table["get"]("windowText"),"Panel.opaque",false,"Panel.focusable",false];
      table.putDefaults(_loc2_);
      _loc2_ = ["Window.background",table["get"]("window"),"Window.foreground",table["get"]("windowText"),"Window.opaque",true,"Window.focusable",true,"Window.modalColor",new org.aswing.plaf.ASColorUIResource(13092805,30),"Window.contentPaneBorder",undefined];
      table.putDefaults(_loc2_);
      _loc2_ = ["Frame.background",table["get"]("window"),"Frame.foreground",table["get"]("windowText"),"Frame.opaque",true,"Frame.focusable",true,"Frame.activeCaption",table["get"]("activeCaption"),"Frame.activeCaptionText",table["get"]("activeCaptionText"),"Frame.activeCaptionBorder",table["get"]("activeCaptionBorder"),"Frame.inactiveCaption",table["get"]("inactiveCaption"),"Frame.inactiveCaptionText",table["get"]("inactiveCaptionText"),"Frame.inactiveCaptionBorder",table["get"]("inactiveCaptionBorder"),"Frame.resizeArrow",table["get"]("inactiveCaption"),"Frame.resizeArrowLight",table["get"]("window"),"Frame.resizeArrowDark",table["get"]("activeCaptionText"),"Frame.titleBarUI",org.aswing.plaf.basic.frame.TitleBarUI,"Frame.resizer",org.aswing.plaf.basic.frame.FrameResizer,"Frame.font",table["get"]("windowFont"),"Frame.border",org.aswing.plaf.basic.border.FrameBorder,"Frame.icon",org.aswing.plaf.basic.frame.TitleIcon,"Frame.iconifiedIcon",org.aswing.plaf.basic.icon.FrameIconifiedIcon,"Frame.normalIcon",org
      .aswing.plaf.basic.icon.FrameNormalIcon,"Frame.maximizeIcon",org.aswing.plaf.basic.icon.FrameMaximizeIcon,"Frame.closeIcon",org.aswing.plaf.basic.icon.FrameCloseIcon];
      table.putDefaults(_loc2_);
      _loc2_ = ["Label.background",new org.aswing.plaf.ASColorUIResource(15198181),"Label.foreground",table["get"]("controlText"),"Label.opaque",false,"Label.focusable",false,"Label.font",table.getFont("controlFont"),"Label.border",undefined];
      table.putDefaults(_loc2_);
      _loc2_ = ["ToolTip.background",new org.aswing.plaf.ASColorUIResource(16777173),"ToolTip.foreground",table["get"]("controlText"),"ToolTip.opaque",true,"ToolTip.focusable",false,"ToolTip.borderColor",table["get"]("controlText"),"ToolTip.font",table.getFont("controlFont"),"ToolTip.border",org.aswing.plaf.basic.border.ToolTipBorder];
      table.putDefaults(_loc2_);
      _loc2_ = ["List.font",table.getFont("controlFont"),"List.background",table["get"]("control"),"List.foreground",table["get"]("controlText"),"List.opaque",false,"List.focusable",true,"List.selectionBackground",new org.aswing.plaf.ASColorUIResource(4473924),"List.selectionForeground",table["get"]("control"),"List.border",undefined];
      table.putDefaults(_loc2_);
      _loc2_ = ["TextField.background",new org.aswing.plaf.ASColorUIResource(15987699),"TextField.foreground",new org.aswing.plaf.ASColorUIResource(0),"TextField.opaque",true,"TextField.focusable",true,"TextField.shadow",new org.aswing.plaf.ASColorUIResource(10066329),"TextField.darkShadow",new org.aswing.plaf.ASColorUIResource(14474973),"TextField.light",new org.aswing.plaf.ASColorUIResource(14474973),"TextField.highlight",new org.aswing.plaf.ASColorUIResource(6710886),"TextField.font",table.getFont("controlFont"),"TextField.border",org.aswing.plaf.basic.border.TextFieldBorder];
      table.putDefaults(_loc2_);
      _loc2_ = ["TextArea.background",new org.aswing.plaf.ASColorUIResource(15987699),"TextArea.foreground",new org.aswing.plaf.ASColorUIResource(0),"TextArea.opaque",true,"TextArea.focusable",true,"TextArea.shadow",new org.aswing.plaf.ASColorUIResource(10066329),"TextArea.darkShadow",new org.aswing.plaf.ASColorUIResource(14474973),"TextArea.light",new org.aswing.plaf.ASColorUIResource(14474973),"TextArea.highlight",new org.aswing.plaf.ASColorUIResource(6710886),"TextArea.font",table.getFont("controlFont"),"TextArea.border",org.aswing.plaf.basic.border.TextAreaBorder];
      table.putDefaults(_loc2_);
      _loc2_ = ["ToolBar.background",table["get"]("window"),"ToolBar.foreground",table["get"]("windowText"),"ToolBar.opaque",true,"ToolBar.focusable",false];
      table.putDefaults(_loc2_);
      _loc2_ = ["ComboBox.background",table["get"]("control"),"ComboBox.foreground",table["get"]("controlText"),"ComboBox.opaque",true,"ComboBox.focusable",false,"ComboBox.font",table.getFont("controlFont"),"ComboBox.shadow",table.getColor("controlShadow"),"ComboBox.darkShadow",table.getColor("controlDkShadow"),"ComboBox.light",table.getColor("controlHighlight"),"ComboBox.highlight",table.getColor("controlLtHighlight"),"ComboBox.border",org.aswing.plaf.basic.border.ComboBoxBorder,"ComboBox.arrowShadowColor",new org.aswing.plaf.ASColorUIResource(0),"ComboBox.arrowLightColor",new org.aswing.plaf.ASColorUIResource(4473924)];
      table.putDefaults(_loc2_);
      _loc2_ = ["Separator.background",undefined,"Separator.foreground",undefined,"Separator.opaque",false,"Separator.focusable",false];
      table.putDefaults(_loc2_);
      _loc2_ = ["Spacer.background",table["get"]("window"),"Spacer.foreground",table["get"]("window"),"Spacer.opaque",false,"Spacer.focusable",false];
      table.putDefaults(_loc2_);
      _loc2_ = ["ProgressBar.background",table["get"]("window"),"ProgressBar.foreground",table["get"]("windowText"),"ProgressBar.opaque",false,"ProgressBar.focusable",false,"ProgressBar.font",new org.aswing.plaf.ASFontUIResource("Tahoma",9),"ProgressBar.border",org.aswing.plaf.basic.border.ProgressBarBorder,"ProgressBar.icon",org.aswing.plaf.basic.icon.ProgressBarIcon,"ProgressBar.progressColor",new org.aswing.plaf.ASColorUIResource(3368652)];
      table.putDefaults(_loc2_);
      _loc2_ = ["Table.background",table["get"]("control"),"Table.foreground",table["get"]("controlText"),"Table.opaque",true,"Table.focusable",true,"Table.font",table.getFont("controlFont"),"Table.selectionBackground",new org.aswing.plaf.ASColorUIResource(6710886),"Table.selectionForeground",table["get"]("control"),"Table.gridColor",new org.aswing.plaf.ASColorUIResource(4473924),"Table.border",undefined];
      table.putDefaults(_loc2_);
      _loc2_ = ["TableHeader.background",new org.aswing.plaf.ASColorUIResource(15198181),"TableHeader.foreground",table["get"]("controlText"),"TableHeader.font",table.getFont("controlFont"),"TableHeader.opaque",false,"TableHeader.focusable",true,"TableHeader.gridColor",new org.aswing.plaf.ASColorUIResource(4473924),"TableHeader.border",undefined,"TableHeader.cellBorder",org.aswing.plaf.basic.border.TableHeaderCellBorder];
      table.putDefaults(_loc2_);
      _loc2_ = ["Slider.background",new org.aswing.plaf.ASColorUIResource(13684944),"Slider.foreground",table["get"]("controlText"),"Slider.opaque",false,"Slider.focusable",true,"Slider.shadow",table.getColor("controlShadow"),"Slider.darkShadow",table.getColor("controlDkShadow"),"Slider.light",table.getColor("controlHighlight"),"Slider.highlight",table.getColor("controlLtHighlight"),"Slider.font",table.getFont("controlFont"),"Slider.border",undefined,"Slider.tickColor",table["get"]("controlDkShadow"),"Slider.progressColor",new org.aswing.plaf.ASColorUIResource(12895470),"Slider.thumb",table["get"]("control"),"Slider.thumbShadow",table["get"]("controlShadow"),"Slider.thumbDarkShadow",table["get"]("controlDkShadow"),"Slider.thumbHighlight",table["get"]("controlHighlight"),"Slider.thumbLightHighlight",table["get"]("controlLtHighlight")];
      table.putDefaults(_loc2_);
      _loc2_ = ["Adjuster.background",new org.aswing.plaf.ASColorUIResource(13684944),"Adjuster.foreground",table["get"]("controlText"),"Adjuster.opaque",false,"Adjuster.focusable",false,"Adjuster.shadow",table.getColor("controlShadow"),"Adjuster.darkShadow",table.getColor("controlDkShadow"),"Adjuster.light",table.getColor("controlHighlight"),"Adjuster.highlight",table.getColor("controlLtHighlight"),"Adjuster.font",table.getFont("controlFont"),"Adjuster.border",undefined,"Adjuster.tickColor",table["get"]("controlDkShadow"),"Adjuster.progressColor",new org.aswing.plaf.ASColorUIResource(12895470),"Adjuster.thumb",table["get"]("control"),"Adjuster.thumbShadow",table["get"]("controlShadow"),"Adjuster.thumbDarkShadow",table["get"]("controlDkShadow"),"Adjuster.thumbHighlight",table["get"]("controlHighlight"),"Adjuster.thumbLightHighlight",table["get"]("controlLtHighlight"),"Adjuster.arrowShadowColor",new org.aswing.plaf.ASColorUIResource(0),"Adjuster.arrowLightColor",new org.aswing.plaf.ASColorUIResource(4473924)];
      table.putDefaults(_loc2_);
      _loc2_ = ["ColorSwatches.background",new org.aswing.plaf.ASColorUIResource(15658734),"ColorSwatches.foreground",table["get"]("controlText"),"ColorSwatches.opaque",false,"ColorSwatches.focusable",false,"ColorSwatches.font",table.getFont("controlFont"),"ColorSwatches.border",undefined];
      table.putDefaults(_loc2_);
      _loc2_ = ["ColorMixer.background",new org.aswing.plaf.ASColorUIResource(15658734),"ColorMixer.foreground",table["get"]("controlText"),"ColorMixer.opaque",false,"ColorMixer.focusable",false,"ColorMixer.font",table.getFont("controlFont"),"ColorMixer.border",undefined];
      table.putDefaults(_loc2_);
      _loc2_ = ["ColorChooser.background",table["get"]("window"),"ColorChooser.foreground",table["get"]("controlText"),"ColorChooser.opaque",false,"ColorChooser.focusable",false,"ColorChooser.font",table.getFont("controlFont"),"ColorChooser.border",org.aswing.plaf.basic.border.ColorChooserBorder];
      table.putDefaults(_loc2_);
      _loc2_ = ["Tree.background",table["get"]("control"),"Tree.foreground",table["get"]("controlText"),"Tree.opaque",true,"Tree.focusable",true,"Tree.font",table.getFont("controlFont"),"Tree.selectionBackground",new org.aswing.plaf.ASColorUIResource(6710886),"Tree.selectionForeground",table["get"]("control"),"Tree.border",undefined];
      table.putDefaults(_loc2_);
      _loc2_ = ["MenuItem.background",table["get"]("menu"),"MenuItem.foreground",table["get"]("menuText"),"MenuItem.opaque",false,"MenuItem.focusable",false,"MenuItem.font",table.getFont("menuFont"),"MenuItem.selectionBackground",new org.aswing.plaf.ASColorUIResource(6710886),"MenuItem.selectionForeground",table["get"]("menu"),"MenuItem.disabledForeground",new org.aswing.plaf.ASColorUIResource(8947848),"MenuItem.acceleratorFont",table.getFont("menuFont"),"MenuItem.acceleratorForeground",table["get"]("menuText"),"MenuItem.acceleratorSelectionForeground",table["get"]("menu"),"MenuItem.border",undefined,"MenuItem.arrowIcon",org.aswing.plaf.basic.icon.MenuItemArrowIcon,"MenuItem.checkIcon",org.aswing.plaf.basic.icon.MenuItemCheckIcon,"MenuItem.margin",new org.aswing.plaf.InsetsUIResource(0,0,0,0)];
      table.putDefaults(_loc2_);
      _loc2_ = ["CheckBoxMenuItem.background",table["get"]("menu"),"CheckBoxMenuItem.foreground",table["get"]("menuText"),"CheckBoxMenuItem.opaque",false,"CheckBoxMenuItem.focusable",false,"CheckBoxMenuItem.font",table.getFont("menuFont"),"CheckBoxMenuItem.selectionBackground",new org.aswing.plaf.ASColorUIResource(6710886),"CheckBoxMenuItem.selectionForeground",table["get"]("menu"),"CheckBoxMenuItem.disabledForeground",new org.aswing.plaf.ASColorUIResource(8947848),"CheckBoxMenuItem.acceleratorFont",table.getFont("menuFont"),"CheckBoxMenuItem.acceleratorForeground",table["get"]("menuText"),"CheckBoxMenuItem.acceleratorSelectionForeground",table["get"]("menu"),"CheckBoxMenuItem.border",undefined,"CheckBoxMenuItem.arrowIcon",org.aswing.plaf.basic.icon.MenuItemArrowIcon,"CheckBoxMenuItem.checkIcon",org.aswing.plaf.basic.icon.CheckBoxMenuItemCheckIcon,"CheckBoxMenuItem.margin",new org.aswing.plaf.InsetsUIResource(0,0,0,0)];
      table.putDefaults(_loc2_);
      _loc2_ = ["RadioButtonMenuItem.background",table["get"]("menu"),"RadioButtonMenuItem.foreground",table["get"]("menuText"),"RadioButtonMenuItem.opaque",false,"RadioButtonMenuItem.focusable",false,"RadioButtonMenuItem.font",table.getFont("menuFont"),"RadioButtonMenuItem.selectionBackground",new org.aswing.plaf.ASColorUIResource(6710886),"RadioButtonMenuItem.selectionForeground",table["get"]("menu"),"RadioButtonMenuItem.disabledForeground",new org.aswing.plaf.ASColorUIResource(8947848),"RadioButtonMenuItem.acceleratorFont",table.getFont("menuFont"),"RadioButtonMenuItem.acceleratorForeground",table["get"]("menuText"),"RadioButtonMenuItem.acceleratorSelectionForeground",table["get"]("menu"),"RadioButtonMenuItem.border",undefined,"RadioButtonMenuItem.arrowIcon",org.aswing.plaf.basic.icon.MenuItemArrowIcon,"RadioButtonMenuItem.checkIcon",org.aswing.plaf.basic.icon.RadioButtonMenuItemCheckIcon,"RadioButtonMenuItem.margin",new org.aswing.plaf.InsetsUIResource(0,0,0,0)];
      table.putDefaults(_loc2_);
      _loc2_ = ["Menu.background",table["get"]("menu"),"Menu.foreground",table["get"]("menuText"),"Menu.opaque",false,"Menu.focusable",false,"Menu.font",table.getFont("menuFont"),"Menu.selectionBackground",new org.aswing.plaf.ASColorUIResource(6710886),"Menu.selectionForeground",table["get"]("menu"),"Menu.disabledForeground",new org.aswing.plaf.ASColorUIResource(8947848),"Menu.acceleratorFont",table.getFont("menuFont"),"Menu.acceleratorForeground",table["get"]("menuText"),"Menu.acceleratorSelectionForeground",table["get"]("menu"),"Menu.border",undefined,"Menu.arrowIcon",org.aswing.plaf.basic.icon.MenuArrowIcon,"Menu.checkIcon",org.aswing.plaf.basic.icon.MenuCheckIcon,"Menu.margin",new org.aswing.plaf.InsetsUIResource(0,0,0,0),"Menu.useMenuBarBackgroundForTopLevel",true,"Menu.menuPopupOffsetX",0,"Menu.menuPopupOffsetY",0,"Menu.submenuPopupOffsetX",0,"Menu.submenuPopupOffsetY",0];
      table.putDefaults(_loc2_);
      _loc2_ = ["PopupMenu.background",table["get"]("menu"),"PopupMenu.foreground",table["get"]("menuText"),"PopupMenu.opaque",true,"PopupMenu.focusable",false,"PopupMenu.font",table.getFont("menuFont"),"PopupMenu.border",org.aswing.plaf.basic.border.PopupMenuBorder];
      table.putDefaults(_loc2_);
      _loc2_ = ["MenuBar.background",table["get"]("menu"),"MenuBar.foreground",table["get"]("menuText"),"MenuBar.opaque",false,"MenuBar.focusable",true,"MenuBar.font",table.getFont("menuFont"),"MenuBar.border",undefined];
      table.putDefaults(_loc2_);
      _loc2_ = ["SplitPane.background",table["get"]("window"),"SplitPane.foreground",table["get"]("controlDkShadow"),"SplitPane.opaque",false,"SplitPane.focusable",true,"SplitPane.font",table.getFont("windowFont"),"SplitPane.border",undefined,"SplitPane.presentDragColor",new org.aswing.plaf.ASColorUIResource(0,40)];
      table.putDefaults(_loc2_);
   }
}
