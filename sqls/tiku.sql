/*
 Navicat Premium Data Transfer

 Source Server         : localhost
 Source Server Type    : MySQL
 Source Server Version : 80046
 Source Host           : localhost:3306
 Source Schema         : tiku

 Target Server Type    : MySQL
 Target Server Version : 80046
 File Encoding         : 65001

 Date: 24/12/2026 14:04:25
*/

SET NAMES utf8mb4;
SET FOREIGN_KEY_CHECKS = 0;

-- ----------------------------
-- Table structure for paper_question_relationship
-- ----------------------------
DROP TABLE IF EXISTS `paper_question_relationship`;
CREATE TABLE `paper_question_relationship`  (
  `id` bigint NOT NULL AUTO_INCREMENT COMMENT '主键ID',
  `paper_id` bigint NULL DEFAULT NULL COMMENT '试卷ID',
  `question_id` bigint NULL DEFAULT NULL COMMENT '题干ID',
  PRIMARY KEY (`id`) USING BTREE
) ENGINE = InnoDB CHARACTER SET = utf8mb4 COLLATE = utf8mb4_0900_ai_ci ROW_FORMAT = Dynamic;

-- ----------------------------
-- Records of paper_question_relationship
-- ----------------------------

-- ----------------------------
-- Table structure for paper_region_relationship
-- ----------------------------
DROP TABLE IF EXISTS `paper_region_relationship`;
CREATE TABLE `paper_region_relationship`  (
  `id` bigint NOT NULL AUTO_INCREMENT COMMENT '主键ID',
  `paper_id` bigint NULL DEFAULT NULL COMMENT '试卷ID',
  `region_id` bigint NULL DEFAULT NULL COMMENT '地区ID',
  PRIMARY KEY (`id`) USING BTREE
) ENGINE = InnoDB CHARACTER SET = utf8mb4 COLLATE = utf8mb4_0900_ai_ci ROW_FORMAT = Dynamic;

-- ----------------------------
-- Records of paper_region_relationship
-- ----------------------------

-- ----------------------------
-- Table structure for tk_paper
-- ----------------------------
DROP TABLE IF EXISTS `tk_paper`;
CREATE TABLE `tk_paper`  (
  `id` bigint NOT NULL AUTO_INCREMENT COMMENT '主键',
  `school_phase` varchar(255) CHARACTER SET utf8mb4 COLLATE utf8mb4_0900_ai_ci NULL DEFAULT NULL COMMENT '学段，小学，初中，高中',
  `grade` varchar(255) CHARACTER SET utf8mb4 COLLATE utf8mb4_0900_ai_ci NULL DEFAULT NULL COMMENT '年级',
  `school_year_start` int NULL DEFAULT 0 COMMENT '学年开始年份',
  `school_year_end` int NULL DEFAULT 0 COMMENT '学年结束年份',
  `school_term` varchar(255) CHARACTER SET utf8mb4 COLLATE utf8mb4_0900_ai_ci NULL DEFAULT NULL COMMENT '学期，第一学期，第二学期',
  `subject` varchar(255) CHARACTER SET utf8mb4 COLLATE utf8mb4_0900_ai_ci NULL DEFAULT NULL COMMENT '科目，语文，数学，英语。。。',
  PRIMARY KEY (`id`) USING BTREE
) ENGINE = InnoDB CHARACTER SET = utf8mb4 COLLATE = utf8mb4_0900_ai_ci ROW_FORMAT = Dynamic;

-- ----------------------------
-- Records of tk_paper
-- ----------------------------

-- ----------------------------
-- Table structure for tk_questions
-- ----------------------------
DROP TABLE IF EXISTS `tk_questions`;
CREATE TABLE `tk_questions`  (
  `id` bigint NOT NULL AUTO_INCREMENT COMMENT '主键',
  `one_module` varchar(255) CHARACTER SET utf8mb4 COLLATE utf8mb4_0900_ai_ci NULL DEFAULT NULL COMMENT '一级模块',
  `two_module` varchar(255) CHARACTER SET utf8mb4 COLLATE utf8mb4_0900_ai_ci NULL DEFAULT NULL COMMENT '二级模块',
  `three_module` varchar(255) CHARACTER SET utf8mb4 COLLATE utf8mb4_0900_ai_ci NULL DEFAULT NULL COMMENT '三级模块，知识点',
  `four_module` varchar(255) CHARACTER SET utf8mb4 COLLATE utf8mb4_0900_ai_ci NULL DEFAULT NULL COMMENT '四层，考法',
  `five_module` varchar(255) CHARACTER SET utf8mb4 COLLATE utf8mb4_0900_ai_ci NULL DEFAULT NULL COMMENT '五层，更细做法',
  `module_code` varchar(255) CHARACTER SET utf8mb4 COLLATE utf8mb4_0900_ai_ci NULL DEFAULT NULL COMMENT '模块代码',
  PRIMARY KEY (`id`) USING BTREE
) ENGINE = InnoDB CHARACTER SET = utf8mb4 COLLATE = utf8mb4_0900_ai_ci ROW_FORMAT = Dynamic;

-- ----------------------------
-- Records of tk_questions
-- ----------------------------

-- ----------------------------
-- Table structure for paper_tags
-- ----------------------------
DROP TABLE IF EXISTS `paper_tags`;
CREATE TABLE `paper_tags`  (
  `id` bigint NOT NULL AUTO_INCREMENT,
  `tag_name` varchar(255) CHARACTER SET utf8mb4 COLLATE utf8mb4_0900_ai_ci NULL DEFAULT NULL COMMENT '标签名称',
  PRIMARY KEY (`id`) USING BTREE
) ENGINE = InnoDB CHARACTER SET = utf8mb4 COLLATE = utf8mb4_0900_ai_ci ROW_FORMAT = Dynamic COMMENT = '试卷标签';

-- ----------------------------
-- Records of paper_tags
-- ----------------------------

-- ----------------------------
-- Table structure for question_tags
-- ----------------------------
DROP TABLE IF EXISTS `question_tags`;
CREATE TABLE `question_tags`  (
  `id` bigint NOT NULL AUTO_INCREMENT,
  `tag_name` varchar(255) CHARACTER SET utf8mb4 COLLATE utf8mb4_0900_ai_ci NULL DEFAULT NULL COMMENT '标签名称',
  `parent_tag_id` bigint NOT NULL DEFAULT 0 COMMENT '父级标签ID',
  PRIMARY KEY (`id`) USING BTREE
) ENGINE = InnoDB CHARACTER SET = utf8mb4 COLLATE = utf8mb4_0900_ai_ci ROW_FORMAT = Dynamic COMMENT = '题目标签';

-- ----------------------------
-- Records of question_tags
-- ----------------------------

-- ----------------------------
-- Table structure for tk_region
-- ----------------------------
DROP TABLE IF EXISTS `tk_region`;
CREATE TABLE `tk_region`  (
  `id` bigint NOT NULL AUTO_INCREMENT COMMENT '主键',
  `country` varchar(255) CHARACTER SET utf8mb4 COLLATE utf8mb4_0900_ai_ci NULL DEFAULT NULL COMMENT '国家',
  `province` varchar(255) CHARACTER SET utf8mb4 COLLATE utf8mb4_0900_ai_ci NULL DEFAULT NULL COMMENT '省',
  `city` varchar(255) CHARACTER SET utf8mb4 COLLATE utf8mb4_0900_ai_ci NULL DEFAULT NULL COMMENT '市',
  `district` varchar(255) CHARACTER SET utf8mb4 COLLATE utf8mb4_0900_ai_ci NULL DEFAULT NULL COMMENT '区/县',
  PRIMARY KEY (`id`) USING BTREE
) ENGINE = InnoDB CHARACTER SET = utf8mb4 COLLATE = utf8mb4_0900_ai_ci ROW_FORMAT = Dynamic;

-- ----------------------------
-- Records of tk_region
-- ----------------------------

SET FOREIGN_KEY_CHECKS = 1;
